// Página Drivers: diagnóstico SOMENTE LEITURA.
//
// A coleta roda em thread separada porque `fwupdmgr get-devices` pode levar
// alguns segundos; a UI abre na hora com um spinner. Nada aqui usa sudo,
// pkexec ou polkit — as sugestões de instalação são texto, para o usuário
// copiar, e o botão de firmware só abre o app de atualizações.
use std::rc::Rc;

use gtk::prelude::*;
use libadwaita::prelude::*;
use libadwaita as adw;
use gtk::gio;

use super::{action_row, copy_button, group, output_view, page_header, scrollable, Ctx};

pub fn build(ctx: &Ctx) -> gtk::Widget {
    let body = gtk::Box::new(gtk::Orientation::Vertical, 20);
    body.set_margin_top(28);
    body.set_margin_bottom(32);
    body.set_margin_start(24);
    body.set_margin_end(24);

    body.append(&page_header(
        "Drivers",
        "Diagnóstico do hardware desta máquina, apenas leitura. Nada é instalado \
         e nenhuma senha é pedida ao abrir esta página.",
    ));

    // Aviso de escopo: o usuário precisa saber por que os botões de instalar
    // não existem aqui.
    let banner = adw::Banner::new(
        "Esta página só consulta. As sugestões abaixo são comandos para você \
         executar no terminal, com a sua autorização.",
    );
    banner.set_revealed(true);
    body.append(&banner);

    // --- resumo ------------------------------------------------------------
    let summary = group("Resumo", "Lê lspci -k, dkms status e fwupdmgr.");
    body.append(&summary);

    let detail = gtk::Box::new(gtk::Orientation::Vertical, 14);
    body.append(&detail);

    // Spinner enquanto a coleta roda.
    let loading = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let spinner = gtk::Spinner::new();
    spinner.start();
    let lbl = gtk::Label::new(Some("Lendo o hardware…"));
    lbl.add_css_class("dim");
    loading.append(&spinner);
    loading.append(&lbl);
    body.append(&loading);

    let (tx, rx) = std::sync::mpsc::channel::<crate::system::DriverReport>();
    std::thread::spawn(move || {
        let _ = tx.send(crate::system::driver_report());
    });

    let summary2 = summary.clone();
    let detail2 = detail.clone();
    let loading2 = loading.clone();
    let ctx2 = ctx.clone();
    let pending = std::rc::Rc::new(std::cell::RefCell::new(Some(rx)));

    gtk::glib::timeout_add_local(std::time::Duration::from_millis(120), move || {
        let taken = pending.borrow_mut().take();
        let Some(rx) = taken else {
            return gtk::glib::ControlFlow::Break;
        };
        match rx.try_recv() {
            Ok(report) => {
                loading2.set_visible(false);
                fill(&summary2, &detail2, &report, &ctx2);
                gtk::glib::ControlFlow::Break
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                // Devolve o receiver para a próxima rodada.
                *pending.borrow_mut() = Some(rx);
                gtk::glib::ControlFlow::Continue
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                loading2.set_visible(false);
                gtk::glib::ControlFlow::Break
            }
        }
    });

    scrollable(&body).upcast()
}

fn fill(
    summary: &adw::PreferencesGroup,
    detail: &gtk::Box,
    r: &crate::system::DriverReport,
    ctx: &Ctx,
) {
    // Resumo: uma linha por subsistema.
    let gpu = r
        .devices
        .iter()
        .find(|d| {
            let l = d.to_lowercase();
            l.contains("vga") || l.contains("3d controller") || l.contains("display")
        })
        .cloned();
    let net = r
        .devices
        .iter()
        .find(|d| {
            let l = d.to_lowercase();
            l.contains("ethernet") || l.contains("network") || l.contains("wireless")
        })
        .cloned();

    match gpu {
        Some(d) => {
            let row = action_row("Vídeo", &d);
            if r.nvidia {
                // NVIDIA presente: o driver em uso decide se é o livre
                // (nouveau) ou o proprietário, e a diferença importa.
                let badge = gtk::Label::new(Some("NVIDIA"));
                badge.add_css_class("pill");
                row.add_suffix(&badge);
            }
            summary.add(&row);
        }
        None => summary.add(&action_row(
            "Vídeo",
            "Nenhuma placa de vídeo PCI encontrada. A máquina pode ser virtual, ou o lspci \
             falhou.",
        )),
    }
    match net {
        Some(d) => summary.add(&action_row("Rede", &d)),
        None => summary.add(&action_row(
            "Rede",
            "Nenhuma placa de rede PCI encontrada (Wi-Fi USB e modems não aparecem no lspci).",
        )),
    }

    let dkms_txt = if r.dkms.ok() && !r.dkms.stdout.trim().is_empty() {
        let n = r
            .dkms
            .stdout
            .lines()
            .filter(|l| !l.trim().is_empty())
            .count();
        if n == 1 {
            "1 módulo gerenciado pelo DKMS".to_string()
        } else {
            format!("{n} módulos gerenciados pelo DKMS")
        }
    } else if r.dkms.ok() {
        "nenhum módulo de terceiros instalado".to_string()
    } else if r.dkms.missing {
        "dkms não instalado".to_string()
    } else {
        "dkms não respondeu".to_string()
    };
    let dkms_row = action_row("Módulos de terceiros", &dkms_txt);

    let fw_txt = if r.fwupd_available {
        "fwupd disponível: o app Atualizações pode verificar firmware.".to_string()
    } else if r.fwupd.is_none() {
        "fwupd não instalado nesta imagem".to_string()
    } else {
        "fwupd presente, mas a consulta não retornou dispositivos.".to_string()
    };
    let fw_row = action_row("Firmware", &fw_txt);
    if r.fwupd_available && crate::system::which("gnome-software").is_some() {
        let b = gtk::Button::with_label("Abrir Atualizações");
        b.add_css_class("flat");
        b.set_valign(gtk::Align::Center);
        let ctx = ctx.clone();
        b.connect_clicked(move |_| {
            let uri = gtk::UriLauncher::new("appstream://org.gnome.Software.desktop");
            let win = ctx.window.clone();
            let ctx2 = ctx.clone();
            uri.launch(Some(&win), gio::Cancellable::NONE, move |res| {
                if let Err(e) = res {
                    ctx2.toast(&format!("Não foi possível abrir a loja: {e}"));
                }
            });
        });
        fw_row.add_suffix(&b);
    }
    summary.add(&dkms_row);
    summary.add(&fw_row);

    // --- sugestões ---------------------------------------------------------
    if !r.hints.is_empty() {
        let sug = group("Sugestões", "Ações que dependem de decisão sua. Nada foi executado.");
        for h in &r.hints {
            let row = action_row("", h);
            row.add_css_class("dim");
            sug.add(&row);
        }
        detail.append(&sug);
    }

    // --- saída crua --------------------------------------------------------
    let raw = group(
        "Diagnóstico completo",
        "Saída exata dos comandos de consulta. Use os botões para copiar.",
    );
    let mut all = String::new();
    all.push_str(&r.pci.render());
    all.push_str("\n\n");
    all.push_str(&r.dkms.render());
    if let Some(f) = &r.fwupd {
        all.push_str("\n\n");
        // O fwupdmgr completo é enorme; o resumo por dispositivo já está no
        // topo da página. Aqui guardamos as primeiras linhas.
        let mut short = f.clone();
        short.stdout = f
            .stdout
            .lines()
            .take(40)
            .collect::<Vec<_>>()
            .join("\n");
        if f.stdout.lines().count() > 40 {
            short.stdout.push_str("\n… (saída truncada em 40 linhas)");
        }
        all.push_str(&short.render());
    }

    let all_rc: Rc<str> = Rc::from(all.as_str());
    let view = output_view(&all, 220);
    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    bar.set_halign(gtk::Align::End);
    bar.append(&copy_button(&ctx.toasts, all_rc.clone(), "Copiar tudo"));
    let copy_pci = copy_button(
        &ctx.toasts,
        Rc::from(r.pci.render().as_str()),
        "Copiar lspci -k",
    );
    bar.append(&copy_pci);
    raw.add(&view);
    raw.add(&bar);
    detail.append(&raw);

    // Nota de transparência: o que este app NUNCA faz.
    let note = action_row(
        "O que esta página não faz",
        "Não instala driver nem mexe em módulo do kernel; nada roda como root. \
         Para instalar, copie o comando e rode no terminal; o sudo pede a senha.",
    );
    note.add_css_class("dim");
    detail.append(&note);
}
