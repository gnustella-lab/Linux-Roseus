//! roseus-monitor — monitor de recursos da Roseus Linux.
//!
//! Substitui o `gnome-system-monitor` no metapacote `roseus-desktop`. O que ele
//! mostra é o que as pessoas realmente abrem aquele app para ver: uso de CPU,
//! memória, swap, rede, discos e os processos que mais consomem.
//!
//! Decisões que valem explicar:
//!
//! - `sysinfo` faz a leitura; não reimplementamos `/proc`. Ler `/proc` à mão é
//!   fácil de errar (campos que mudam de posição entre kernels, contagem de CPU
//!   com `cpuN` esparso) e a crate já lida com isso.
//! - A atualização é por `glib::timeout_add_seconds_local`, não por thread com
//!   canal. Uma thread exigiria sincronizar o estado com a UI principal; o
//!   timer roda na própria main loop e mantém tudo numa thread só.
//! - Não existe flag de "primeira leitura": o `Coletor::new` já faz a leitura
//!   inicial (CPU, memória, processos) e o primeiro tick, um segundo depois,
//!   tem delta suficiente para CPU e para o uso por processo.
//! - A coleta vive em `collect.rs`, sem GTK, para poder ser testada sem display.

mod collect;
mod theme;

use std::cell::RefCell;
use std::rc::Rc;

// `glib` vem do gtk4 (é re-exportado); declarar a crate direto exigiria
// fixar uma versão que pode divergir da que o gtk4 usa.
use adw::prelude::*;
use gtk::glib;

use collect::{formata_taxa, gib, Coletor, ProcessoInfo, Snapshot};

const INTERVALO_SEG: u32 = 1;
const MAX_PROCESSOS: usize = 20;
const MAX_BUSCA: usize = 50;

/// Widgets que o timer atualiza. Criados uma vez; só as listas de discos e
/// processos são repovoadas a cada leitura.
struct Tela {
    pausar: gtk::ToggleButton,
    barra_cpu: gtk::ProgressBar,
    nucleos: Vec<(adw::ActionRow, gtk::ProgressBar)>,
    linha_ram: adw::ActionRow,
    barra_ram: gtk::ProgressBar,
    linha_swap: adw::ActionRow,
    barra_swap: gtk::ProgressBar,
    linha_rede: adw::ActionRow,
    caixa_discos: gtk::Box,
    caixa_procs: gtk::Box,
    toast: adw::ToastOverlay,
    filtro: Rc<RefCell<String>>,
}

fn main() -> glib::ExitCode {
    let app = adw::Application::builder()
        .application_id("org.roseus.Monitor")
        .build();

    app.connect_activate(construir_ui);
    app.run()
}

fn construir_ui(app: &adw::Application) {
    theme::install();

    let janela = adw::ApplicationWindow::builder()
        .application(app)
        .title("Monitor do Sistema")
        .default_width(780)
        .default_height(640)
        .build();

    let coletor = Rc::new(RefCell::new(Coletor::new()));

    // --- barra de título ---------------------------------------------------
    let cabecalho = gtk::HeaderBar::new();
    let titulo = adw::WindowTitle::new("Monitor do Sistema", "Roseus Linux");
    cabecalho.set_title_widget(Some(&titulo));

    let pausar = gtk::ToggleButton::new();
    pausar.set_icon_name("media-playback-pause");
    pausar.set_tooltip_text(Some("Pausar atualização"));
    pausar.set_valign(gtk::Align::Center);
    cabecalho.pack_end(&pausar);
    pausar.connect_toggled(|botao| {
        if botao.is_active() {
            botao.set_icon_name("media-playback-start");
            botao.set_tooltip_text(Some("Retomar atualização"));
        } else {
            botao.set_icon_name("media-playback-pause");
            botao.set_tooltip_text(Some("Pausar atualização"));
        }
    });

    // --- processador -------------------------------------------------------
    let grupo_cpu = adw::PreferencesGroup::builder()
        .title("Processador")
        .build();

    let barra_cpu = gtk::ProgressBar::new();
    barra_cpu.set_show_text(true);
    barra_cpu.set_fraction(0.0);
    barra_cpu.set_text(Some("0%"));
    let linha_cpu = linha_com_barra("Uso total", &barra_cpu, 280);
    grupo_cpu.add(&linha_cpu);

    // Um núcleo por linha; a lista de CPUs já foi populada no `Coletor::new`,
    // então o número de linhas não muda enquanto a janela existir.
    let mut nucleos = Vec::new();
    let n = coletor.borrow().ncores();
    for i in 0..n {
        let barra = gtk::ProgressBar::new();
        barra.set_fraction(0.0);
        let linha = adw::ActionRow::builder()
            .title(format!("Núcleo {}", i + 1))
            .build();
        linha.set_subtitle("0%");
        barra.set_valign(gtk::Align::Center);
        barra.set_size_request(180, -1);
        linha.add_suffix(&barra);
        grupo_cpu.add(&linha);
        nucleos.push((linha, barra));
    }

    // --- memória -----------------------------------------------------------
    let grupo_mem = adw::PreferencesGroup::builder().title("Memória").build();

    let barra_ram = gtk::ProgressBar::new();
    barra_ram.set_fraction(0.0);
    let linha_ram = linha_com_barra("RAM", &barra_ram, 280);
    linha_ram.set_subtitle("—");
    grupo_mem.add(&linha_ram);

    let barra_swap = gtk::ProgressBar::new();
    barra_swap.set_fraction(0.0);
    let linha_swap = linha_com_barra("Swap", &barra_swap, 280);
    linha_swap.set_subtitle("—");
    grupo_mem.add(&linha_swap);

    // --- rede --------------------------------------------------------------
    let grupo_rede = adw::PreferencesGroup::builder().title("Rede").build();
    let linha_rede = adw::ActionRow::builder().title("Tráfego").build();
    linha_rede.set_subtitle("exceto loopback");
    grupo_rede.add(&linha_rede);

    // --- discos ------------------------------------------------------------
    let grupo_discos = adw::PreferencesGroup::builder().title("Discos").build();
    let caixa_discos = gtk::Box::new(gtk::Orientation::Vertical, 6);
    grupo_discos.add(&caixa_discos);

    // --- processos ---------------------------------------------------------
    let grupo_procs = adw::PreferencesGroup::builder()
        .title("Processos")
        .description("Ordenados por CPU; a busca encontra pelo nome ou pelo PID")
        .build();

    let busca = gtk::SearchEntry::new();
    busca.set_placeholder_text(Some("Buscar por nome ou PID"));
    busca.set_margin_top(6);
    busca.set_margin_bottom(6);
    grupo_procs.add(&busca);

    let caixa_procs = gtk::Box::new(gtk::Orientation::Vertical, 4);
    grupo_procs.add(&caixa_procs);

    // --- montagem ----------------------------------------------------------
    let pagina = adw::PreferencesPage::new();
    pagina.add(&grupo_cpu);
    pagina.add(&grupo_mem);
    pagina.add(&grupo_rede);
    pagina.add(&grupo_discos);
    pagina.add(&grupo_procs);

    let vista = adw::ToolbarView::new();
    vista.add_top_bar(&cabecalho);
    vista.set_content(Some(&pagina));

    let toast = adw::ToastOverlay::new();
    toast.set_child(Some(&vista));
    janela.set_content(Some(&toast));

    let filtro = Rc::new(RefCell::new(String::new()));
    {
        let filtro = filtro.clone();
        busca.connect_search_changed(move |entrada| {
            *filtro.borrow_mut() = entrada.text().to_string();
        });
    }

    let tela = Rc::new(Tela {
        pausar,
        barra_cpu,
        nucleos,
        linha_ram,
        barra_ram,
        linha_swap,
        barra_swap,
        linha_rede,
        caixa_discos,
        caixa_procs,
        toast,
        filtro,
    });

    // Primeira pintura imediata: sem ela a janela abriria vazia até o tick.
    {
        let mut c = coletor.borrow_mut();
        let snap = c.sample();
        drop(c);
        atualizar(&snap, &tela, &janela, &coletor);
    }

    // Timer na main loop: atualiza os widgets e o estado juntos.
    {
        let coletor = coletor.clone();
        let tela = tela.clone();
        let janela = janela.clone();

        glib::timeout_add_seconds_local(INTERVALO_SEG, move || {
            if tela.pausar.is_active() {
                return glib::ControlFlow::Continue;
            }
            let snap = coletor.borrow_mut().sample();
            atualizar(&snap, &tela, &janela, &coletor);
            glib::ControlFlow::Continue
        });
    }

    janela.present();
}

/// Cria uma linha `Rótulo | barra` no estilo de `adw::ActionRow`.
fn linha_com_barra(titulo: &str, barra: &gtk::ProgressBar, largura: i32) -> adw::ActionRow {
    let linha = adw::ActionRow::builder().title(titulo).build();
    barra.set_valign(gtk::Align::Center);
    barra.set_size_request(largura, -1);
    linha.add_suffix(barra);
    linha
}

/// Copia uma leitura para os widgets.
fn atualizar(
    snap: &Snapshot,
    tela: &Tela,
    janela: &adw::ApplicationWindow,
    coletor: &Rc<RefCell<Coletor>>,
) {
    // Processador
    tela.barra_cpu.set_fraction(snap.cpu_global as f64 / 100.0);
    tela.barra_cpu
        .set_text(Some(&format!("{:.0}%", snap.cpu_global)));

    for (i, (linha, barra)) in tela.nucleos.iter().enumerate() {
        let uso = snap.cpus.get(i).copied().unwrap_or(0.0);
        barra.set_fraction(uso as f64 / 100.0);
        linha.set_subtitle(&format!("{uso:.0}%"));
    }

    // Memória
    let frac_ram = fracao(snap.mem_used, snap.mem_total);
    tela.barra_ram.set_fraction(frac_ram);
    tela.linha_ram.set_subtitle(&format!(
        "{} de {}",
        gib(snap.mem_used),
        gib(snap.mem_total)
    ));

    if snap.swap_total > 0 {
        tela.barra_swap
            .set_fraction(fracao(snap.swap_used, snap.swap_total));
        tela.linha_swap.set_subtitle(&format!(
            "{} de {}",
            gib(snap.swap_used),
            gib(snap.swap_total)
        ));
    } else {
        tela.barra_swap.set_fraction(0.0);
        tela.linha_swap.set_subtitle("sem swap");
    }

    // Rede
    tela.linha_rede.set_subtitle(&format!(
        "↓ {}   ↑ {} · exceto loopback",
        formata_taxa(snap.rx_bytes_s),
        formata_taxa(snap.tx_bytes_s)
    ));

    // Discos: recria as linhas. São poucos; recriar evita guardar referência a
    // widgets que somem quando um disco é montado ou removido.
    limpar(&tela.caixa_discos);
    for disco in &snap.disks {
        let linha = adw::ActionRow::builder().title(&disco.local).build();
        linha.set_subtitle(&format!("{} de {}", gib(disco.usado), gib(disco.total)));

        let barra = gtk::ProgressBar::new();
        barra.set_fraction(fracao(disco.usado, disco.total));
        barra.set_valign(gtk::Align::Center);
        barra.set_size_request(180, -1);
        linha.add_suffix(&barra);

        tela.caixa_discos.append(&linha);
    }

    // Processos: a lista do coletor já vem ordenada por CPU (desc) e com
    // empate por memória. A busca filtra mantendo essa ordem.
    limpar(&tela.caixa_procs);
    let filtro = tela.filtro.borrow().trim().to_lowercase();
    let limite = if filtro.is_empty() {
        MAX_PROCESSOS
    } else {
        MAX_BUSCA
    };

    let mut mostrados = 0;
    for processo in &snap.processos {
        if mostrados >= limite {
            break;
        }
        let combina = filtro.is_empty()
            || processo.name.to_lowercase().contains(&filtro)
            || processo.pid.to_string().contains(&filtro);
        if !combina {
            continue;
        }
        mostrados += 1;
        let linha = linha_processo(processo, snap.mem_total, janela, coletor, &tela.toast);
        tela.caixa_procs.append(&linha);
    }
}

/// Uma linha de processo com o botão que abre a confirmação de encerramento.
fn linha_processo(
    processo: &ProcessoInfo,
    mem_total: u64,
    janela: &adw::ApplicationWindow,
    coletor: &Rc<RefCell<Coletor>>,
    toast: &adw::ToastOverlay,
) -> adw::ActionRow {
    let pct_mem = if mem_total > 0 {
        processo.mem_bytes as f64 / mem_total as f64 * 100.0
    } else {
        0.0
    };

    let linha = adw::ActionRow::builder().title(&processo.name).build();
    linha.set_subtitle(&format!(
        "PID {} · CPU {:.1}% · Memória {} ({pct_mem:.1}%)",
        processo.pid,
        processo.cpu,
        gib(processo.mem_bytes)
    ));

    let botao = gtk::Button::with_label("Encerrar");
    botao.add_css_class("destructive-action");
    botao.set_valign(gtk::Align::Center);
    botao.set_tooltip_text(Some("Encerrar este processo (SIGTERM)"));

    let janela = janela.clone();
    let coletor = coletor.clone();
    let toast = toast.clone();
    let pid = processo.pid;
    let nome = processo.name.clone();
    botao.connect_clicked(move |_| {
        confirmar_encerramento(&janela, &coletor, &toast, pid, &nome);
    });

    linha.add_suffix(&botao);
    linha
}

/// Pergunta antes de matar: SIGTERM é educado, mas ainda pode custar trabalho.
fn confirmar_encerramento(
    janela: &adw::ApplicationWindow,
    coletor: &Rc<RefCell<Coletor>>,
    toast: &adw::ToastOverlay,
    pid: u32,
    nome: &str,
) {
    let dialogo = adw::MessageDialog::new(
        Some(janela),
        Some(&format!("Encerrar {nome}?")),
        Some("O processo recebe SIGTERM e tem alguns segundos para sair. Trabalho não salvo pode ser perdido."),
    );
    dialogo.add_response("cancelar", "Cancelar");
    dialogo.add_response("encerrar", "Encerrar");
    dialogo.set_response_appearance("encerrar", adw::ResponseAppearance::Destructive);
    dialogo.set_default_response(Some("cancelar"));
    dialogo.set_close_response("cancelar");

    let coletor = coletor.clone();
    let toast = toast.clone();
    dialogo.connect_response(None, move |dialogo: &adw::MessageDialog, resposta: &str| {
        if resposta == "encerrar" {
            let ok = coletor.borrow_mut().kill(pid);
            let aviso = if ok {
                format!("Processo {pid} encerrado.")
            } else {
                format!("Não foi possível encerrar o processo {pid} (permissão negada?).")
            };
            let aviso = adw::Toast::new(&aviso);
            aviso.set_timeout(3);
            toast.add_toast(aviso);
        }
        dialogo.close();
    });

    dialogo.present();
}

/// Fração 0..1 segura contra divisão por zero.
fn fracao(parte: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        (parte as f64 / total as f64).clamp(0.0, 1.0)
    }
}

/// Remove todos os filhos de uma caixa antes de repovoá-la.
fn limpar(caixa: &gtk::Box) {
    while let Some(filho) = caixa.first_child() {
        caixa.remove(&filho);
    }
}