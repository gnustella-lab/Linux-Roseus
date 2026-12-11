// Página Aplicativos: não inventa loja. Abre o gnome-software via
// gtk::UriLauncher / gio::AppInfo, que é o que a imagem instala
// (gnome-software + gnome-software-plugin-flatpak + plugin fwupd).
use gtk::prelude::*;
use libadwaita::prelude::*;
use libadwaita as adw;
use gtk::gio;

use super::{action_row, group, page_header, scrollable, Ctx};

pub fn build(ctx: &Ctx) -> gtk::Widget {
    let body = gtk::Box::new(gtk::Orientation::Vertical, 20);
    body.set_margin_top(28);
    body.set_margin_bottom(32);
    body.set_margin_start(24);
    body.set_margin_end(24);

    body.append(&page_header(
        "Aplicativos",
        "A loja da Roseus é o GNOME Software, com o Flathub já configurado. \
         Os aplicativos da distro também estão no menu do Cinnamon.",
    ));

    // --- loja --------------------------------------------------------------
    let store = group("Loja de aplicativos", "");
    let row = action_row(
        "GNOME Software",
        "Instala, atualiza e remove aplicativos do Debian e do Flathub.",
    );
    let open = gtk::Button::with_label("Abrir a loja");
    open.add_css_class("suggested-action");
    open.set_valign(gtk::Align::Center);
    {
        let ctx = ctx.clone();
        open.connect_clicked(move |_| open_store(&ctx));
    }
    row.add_suffix(&open);
    store.add(&row);

    let flat = action_row(
        "Flathub",
        if crate::system::which("flatpak").is_some() {
            "Remoto configurado no sistema: os apps Flatpak aparecem na mesma loja."
        } else {
            "flatpak não está instalado nesta imagem."
        },
    );
    store.add(&flat);
    body.append(&store);
    body.append(&sources_section());

    // --- já instalados -----------------------------------------------------
    let installed = group(
        "Já vem com a Roseus",
        "Aplicativos que a distro inclui por padrão.",
    );
    let apps: [(&str, &str, &str); 6] = [
        (
            "Roseus Calculator",
            "Calculadora científica em Rust, no lugar do gnome-calculator.",
            "org.roseus.Calculator",
        ),
        (
            "Flectar Mail",
            "Cliente de e-mail nativo da distro, no lugar do Thunderbird.",
            "com.flectar.mail",
        ),
        (
            "Helium",
            "Navegador configurado como padrão.",
            "helium",
        ),
        (
            "GNOME Terminal",
            "Terminal padrão do Cinnamon.",
            "org.gnome.Terminal",
        ),
        (
            "Nemo",
            "Gerenciador de arquivos do Cinnamon.",
            "nemo",
        ),
        (
            "Timeshift",
            "Snapshots do sistema antes de grandes mudanças.",
            "timeshift-gtk",
        ),
    ];
    for (name, desc, bin) in apps {
        let r = action_row(name, desc);
        // Sonda dupla: alguns itens são comandos, outros só existem como .desktop.
        let present = crate::system::which(bin).is_some()
            || gio::DesktopAppInfo::new(&format!("{bin}.desktop")).is_some();
        let badge = gtk::Label::new(Some(if present {
            "instalado"
        } else {
            "no pacote"
        }));
        badge.add_css_class("pill");
        r.add_suffix(&badge);
        installed.add(&r);
    }
    body.append(&installed);

    // --- produtividade -----------------------------------------------------
    let office = group("Escritório e mídia", "");
    for (t, s) in [
        ("LibreOffice", "Suíte de escritório com interface em português do Brasil."),
        ("VLC", "Reprodutor de vídeo com codecs para a maioria dos formatos."),
        ("mpv", "Reprodutor para vídeo local e streaming."),
    ] {
        office.add(&action_row(t, s));
    }
    body.append(&office);

    let note = action_row(
        "Sem loja própria",
        "A Roseus não mantém uma central de aplicativos separada: o GNOME Software \
         já fala com o Debian e com o Flathub, e um segundo catálogo só duplicaria \
         a origem dos pacotes.",
    );
    note.add_css_class("dim");
    body.append(&note);

    scrollable(&body).upcast()
}

/// De onde vêm os pacotes. Separado da "Loja" porque a loja é uma ação e as
/// fontes são um fato do sistema.
fn sources_section() -> adw::PreferencesGroup {
    let g = group("Fontes", "");
    g.add(&action_row(
        "Repositório Debian",
        "trixie (stable). É de onde vêm os pacotes do sistema e a maior parte dos apps.",
    ));
    if crate::system::which("flatpak").is_some() {
        g.add(&action_row(
            "Flathub",
            "Habilitado em /etc/flatpak/remotes.d/flathub.flatpakrepo para todos os usuários.",
        ));
    }
    g
}

/// Abre a loja. Tenta o app instalado; se o GNOME Software não estiver
/// presente, cai para a busca por AppStream via gio, e por último avisa.
fn open_store(ctx: &Ctx) {
    if crate::system::which("gnome-software").is_some() {
        if let Some(info) =
            gio::DesktopAppInfo::new("org.gnome.Software.desktop")
        {
            match info.launch(&[], gio::AppLaunchContext::NONE) {
                Ok(()) => {
                    ctx.toast("Loja aberta.");
                    return;
                }
                Err(e) => {
                    ctx.toast(&format!("A loja falhou ao abrir: {e}"));
                }
            }
        }
        match crate::system::launch_program(&["gnome-software"]) {
            Ok(()) => {
                ctx.toast("Loja aberta.");
                return;
            }
            Err(e) => ctx.toast(&e),
        }
    }

    // Sem loja instalada: a busca por pacote é o caminho honesto.
    let launcher = gtk::UriLauncher::new("appstream://org.gnome.Software.desktop");
    let win = ctx.window.clone();
    let ctx2 = ctx.clone();
    launcher.launch(Some(&win), gio::Cancellable::NONE, move |res| {
        if let Err(e) = res {
            ctx2.toast(&format!(
                "O GNOME Software não está instalado ({e}). Instale com: sudo apt install \
                 gnome-software gnome-software-plugin-flatpak"
            ));
        }
    });
}
