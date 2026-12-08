//! roseus-monitor — monitor de recursos da Roseus Linux.
//!
//! Substitui o `gnome-system-monitor` no metapacote `roseus-desktop`. O que ele
//! mostra é o que as pessoas realmente abrem aquele app para ver: uso de CPU,
//! memória, swap, discos e os processos que mais consomem.
//!
//! Decisões que valem explicar:
//!
//! - `sysinfo` faz a leitura; não reimplementamos `/proc`. Ler `/proc` à mão é
//!   fácil de errar (campos que mudam de posição entre kernels, contagem de CPU
//!   com `cpuN` esparso) e a crate já lida com isso.
//! - A atualização é por `glib::timeout_add_seconds_local`, não por thread com
//!   canal. Uma thread exigiria sincronizar o estado com a UI principal; o
//!   timer roda na própria main loop e mantém tudo numa thread só.
//! - O primeiro tick é descartado para CPU: `sysinfo` calcula o uso como delta
//!   entre duas leituras, e na primeira não há delta — mostraria 0% ou lixo.

use std::cell::RefCell;
use std::rc::Rc;

// `glib` vem do gtk4 (é re-exportado); declarar a crate direto exigiria
// fixar uma versão que pode divergir da que o gtk4 usa.
use gtk::glib;
use adw::prelude::*;
use gtk::prelude::*;
use sysinfo::{Disks, System};

const INTERVALO_SEG: u32 = 2;

/// Estado compartilhado entre o timer e os widgets.
struct Estado {
    sys: System,
    discos: Disks,
    primeira_leitura: bool,
}

fn main() -> glib::ExitCode {
    let app = adw::Application::builder()
        .application_id("org.roseus.Monitor")
        .build();

    app.connect_activate(construir_ui);
    app.run()
}

/// Formata bytes como GiB com uma casa, que é como as pessoas leem memória.
fn gib(bytes: u64) -> String {
    format!("{:.1} GiB", bytes as f64 / 1024.0 / 1024.0 / 1024.0)
}

fn construir_ui(app: &adw::Application) {
    let janela = adw::ApplicationWindow::builder()
        .application(app)
        .title("Monitor do Sistema")
        .default_width(720)
        .default_height(560)
        .build();

    let cabecalho = adw::HeaderBar::new();

    let barra_cpu = gtk::ProgressBar::new();
    barra_cpu.set_show_text(true);
    let barra_mem = gtk::ProgressBar::new();
    barra_mem.set_show_text(true);
    let barra_swap = gtk::ProgressBar::new();
    barra_swap.set_show_text(true);

    let grupo_cpu = adw::PreferencesGroup::builder().title("Processador").build();
    grupo_cpu.add(&linha_com_barra("Uso", &barra_cpu));

    let grupo_mem = adw::PreferencesGroup::builder().title("Memória").build();
    grupo_mem.add(&linha_com_barra("RAM", &barra_mem));
    grupo_mem.add(&linha_com_barra("Swap", &barra_swap));

    // Discos: um rótulo por ponto de montagem. Lista simples porque a maior
    // parte das máquinas tem um ou dois.
    let grupo_discos = adw::PreferencesGroup::builder().title("Discos").build();
    let caixa_discos = gtk::Box::new(gtk::Orientation::Vertical, 6);
    grupo_discos.add(&caixa_discos);

    // Processos: as 8 maiores por CPU. Uma tabela completa exigiria
    // GtkColumnView e ordenação; o objetivo aqui é "o que está pesando agora".
    let grupo_procs = adw::PreferencesGroup::builder()
        .title("Processos")
        .description("Os que mais consomem CPU neste instante")
        .build();
    let caixa_procs = gtk::Box::new(gtk::Orientation::Vertical, 4);
    grupo_procs.add(&caixa_procs);

    // `PreferencesPage` já cuida do scroll; empilhar tudo numa box e depois
    // passar a página seria montar a árvore duas vezes.
    let pagina = adw::PreferencesPage::new();
    pagina.add(&grupo_cpu);
    pagina.add(&grupo_mem);
    pagina.add(&grupo_discos);
    pagina.add(&grupo_procs);

    let vista = adw::ToolbarView::new();
    vista.add_top_bar(&cabecalho);
    vista.set_content(Some(&pagina));

    janela.set_content(Some(&vista));

    let estado = Rc::new(RefCell::new(Estado {
        sys: System::new_all(),
        discos: Disks::new_with_refreshed_list(),
        primeira_leitura: true,
    }));

    // Timer na main loop: atualiza os widgets e o estado juntos.
    {
        let estado = estado.clone();
        let barra_cpu = barra_cpu.clone();
        let barra_mem = barra_mem.clone();
        let barra_swap = barra_swap.clone();
        let caixa_discos = caixa_discos.clone();
        let caixa_procs = caixa_procs.clone();

        glib::timeout_add_seconds_local(INTERVALO_SEG, move || {
            let mut st = estado.borrow_mut();
            st.sys.refresh_cpu_usage();
            st.sys.refresh_memory();
            st.discos.refresh(true);

            let uso_cpu = st.sys.global_cpu_usage() / 100.0;
            barra_cpu.set_fraction(uso_cpu as f64);
            barra_cpu.set_text(Some(&format!("{:.0}%", uso_cpu * 100.0)));

            let total = st.sys.total_memory();
            let usado = st.sys.used_memory();
            let frac_mem = if total > 0 {
                usado as f64 / total as f64
            } else {
                0.0
            };
            barra_mem.set_fraction(frac_mem);
            barra_mem.set_text(Some(&format!("{} de {}", gib(usado), gib(total))));

            let st_total = st.sys.total_swap();
            let st_usado = st.sys.used_swap();
            let frac_swap = if st_total > 0 {
                st_usado as f64 / st_total as f64
            } else {
                0.0
            };
            barra_swap.set_fraction(frac_swap);
            barra_swap.set_text(Some(&if st_total > 0 {
                format!("{} de {}", gib(st_usado), gib(st_total))
            } else {
                "sem swap".to_string()
            }));

            // Discos: recria as linhas. São poucas; recriar evita manter
            // referência a widgets que podem sumir quando um disco é montado.
            while let Some(filho) = caixa_discos.first_child() {
                caixa_discos.remove(&filho);
            }
            for disco in st.discos.list() {
                let total = disco.total_space();
                let livre = disco.available_space();
                let usado = total.saturating_sub(livre);
                let pct = if total > 0 {
                    usado as f64 / total as f64 * 100.0
                } else {
                    0.0
                };
                let rotulo = gtk::Label::new(Some(&format!(
                    "{} — {} de {} ({:.0}%)",
                    disco.mount_point().display(),
                    gib(usado),
                    gib(total),
                    pct
                )));
                rotulo.set_xalign(0.0);
                caixa_discos.append(&rotulo);
            }

            if st.primeira_leitura {
                st.primeira_leitura = false;
            } else {
                let mut procs: Vec<(String, f32)> = st
                    .sys
                    .processes()
                    .values()
                    .map(|p| (p.name().to_string_lossy().to_string(), p.cpu_usage()))
                    .collect();
                procs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
                procs.truncate(8);

                while let Some(filho) = caixa_procs.first_child() {
                    caixa_procs.remove(&filho);
                }
                for (nome, cpu) in procs {
                    let rotulo = gtk::Label::new(Some(&format!("{nome} — {cpu:.1}% de CPU")));
                    rotulo.set_xalign(0.0);
                    caixa_procs.append(&rotulo);
                }
            }

            glib::ControlFlow::Continue
        });
    }

    janela.present();
}

/// Cria uma linha `Rótulo | barra` no estilo de `adw::ActionRow`.
fn linha_com_barra(titulo: &str, barra: &gtk::ProgressBar) -> adw::ActionRow {
    let linha = adw::ActionRow::builder().title(titulo).build();
    barra.set_valign(gtk::Align::Center);
    barra.set_size_request(280, -1);
    linha.add_suffix(barra);
    linha
}
