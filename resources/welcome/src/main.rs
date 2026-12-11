// roseus-welcome — aplicativo de boas-vindas da Roseus Linux.
//
// Janela GTK4/libadwaita com cinco páginas: Início, Drivers, Aplicativos,
// Atalhos e Sobre. Nada aqui roda como root sem um clique explícito: a
// detecção de drivers usa apenas subprocessos de leitura (lspci, dkms, fwupd)
// e o instalador só sobe depois do botão "Instalar a Roseus".
//
// Opções de linha de comando (usadas também pelo teste gráfico em Xephyr):
//   --page=<inicio|drivers|aplicativos|atalhos|sobre>  abre direto na página
//   --os-release=<caminho>                             lê outro os-release
//   --version / --help
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use gtk::gio;

mod pages;
mod system;
mod theme;

use pages::Ctx;

const APP_ID: &str = "org.roseus.Welcome";

#[derive(Default, Clone)]
pub struct Options {
    pub page: Option<String>,
    pub os_release: Option<String>,
}

fn main() {
    if let Err(e) = gtk::init() {
        eprintln!("roseus-welcome: não foi possível iniciar o GTK: {e}");
        std::process::exit(1);
    }

    let mut opts = Options::default();
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--version" | "-v" => {
                println!("roseus-welcome {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            "--help" | "-h" => {
                println!(
                    "roseus-welcome — boas-vindas à Roseus Linux\n\n\
                     Uso: roseus-welcome [--page=<página>] [--os-release=<arquivo>]\n\n\
                     Páginas: inicio, drivers, aplicativos, atalhos, sobre\n\n\
                     Sem --page, abre em 'inicio'. A página também pode ser trocada\n\
                     pelos atalhos Alt+1 a Alt+5."
                );
                return;
            }
            other => {
                if let Some(v) = other.strip_prefix("--page=") {
                    opts.page = Some(v.to_string());
                } else if let Some(v) = other.strip_prefix("--os-release=") {
                    opts.os_release = Some(v.to_string());
                } else {
                    eprintln!("roseus-welcome: argumento ignorado: {other}");
                }
            }
        }
    }

    let opts = Rc::new(opts);
    let app = gtk::Application::builder()
        .application_id(APP_ID)
        // NON_UNIQUE: cada invocação é uma janela própria. Sem isso, um
        // `roseus-welcome --page=sobre` com outra instância aberta só traria a
        // janela existente para a frente e a página pedida seria ignorada.
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();

    let opts_activate = opts.clone();
    app.connect_activate(move |app| {
        build_ui(app, &opts_activate);
    });

    // run_with_args com só o argv[0]: as opções próprias (--page, --os-release)
    // já foram lidas acima. Se passarmos o argv completo, o GOption do GtkApplication
    // tenta interpretá-las e aborta com "Opção ... desconhecida".
    let code = app.run_with_args(&["roseus-welcome"]);
    std::process::exit(code.get() as i32);
}

fn build_ui(app: &gtk::Application, opts: &Options) {
    theme::install();

    let os = system::OsRelease::load(opts.os_release.as_deref());
    let version_line = os
        .as_ref()
        .map(|o| o.version_line())
        .unwrap_or_else(|| format!("{} · Centifolia", env!("CARGO_PKG_VERSION")));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Boas-vindas à Roseus")
        .default_width(1000)
        .default_height(700)
        .build();

    // --- barra de título ---------------------------------------------------
    let title = adw::WindowTitle::new("Boas-vindas à Roseus", &version_line);
    let header = gtk::HeaderBar::new();
    header.set_title_widget(Some(&title));

    let btn_about = gtk::Button::from_icon_name("help-about-symbolic");
    btn_about.set_tooltip_text(Some("Sobre a Roseus"));
    header.pack_end(&btn_about);

    // --- pilha de páginas --------------------------------------------------
    let stack = gtk::Stack::new();
    stack.set_vexpand(true);
    stack.set_hexpand(true);
    stack.set_transition_type(gtk::StackTransitionType::Crossfade);

    // --- barra lateral -----------------------------------------------------
    let sidebar = build_sidebar();
    let nav_page = adw::NavigationPage::new(&stack, "Início");

    let split = adw::NavigationSplitView::new();
    split.set_min_sidebar_width(238.0);
    split.set_max_sidebar_width(292.0);
    split.set_sidebar_width_fraction(0.24);
    split.set_sidebar(Some(&adw::NavigationPage::new(&sidebar, "Seções")));
    split.set_content(Some(&nav_page));

    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);
    toolbar.set_content(Some(&split));

    let toast = adw::ToastOverlay::new();
    toast.set_child(Some(&toolbar));

    window.set_content(Some(&toast));

    let ctx = Ctx {
        window: window.clone(),
        stack: stack.clone(),
        nav: nav_page.clone(),
        sidebar: sidebar.clone(),
        toasts: toast.clone(),
        os: os.clone(),
    };

    ctx.stack.add_titled(
        &pages::inicio::build(&ctx),
        Some("inicio"),
        "Início",
    );
    ctx.stack.add_titled(
        &pages::drivers::build(&ctx),
        Some("drivers"),
        "Drivers",
    );
    ctx.stack.add_titled(
        &pages::aplicativos::build(&ctx),
        Some("aplicativos"),
        "Aplicativos",
    );
    ctx.stack.add_titled(
        &pages::atalhos::build(&ctx),
        Some("atalhos"),
        "Atalhos",
    );
    ctx.stack.add_titled(&pages::sobre::build(&ctx), Some("sobre"), "Sobre");

    // --- navegação ---------------------------------------------------------
    let syncing = Rc::new(Cell::new(false));
    {
        let ctx = ctx.clone();
        let syncing = syncing.clone();
        ctx.sidebar.clone().connect_row_selected(move |_, row| {
            if syncing.get() {
                return;
            }
            let Some(row) = row else { return };
            // O índice da linha inclui o cabeçalho de marca no topo, que não é
            // uma página. Sem o -1, clicar em "Início" abria "Drivers".
            let Some(index) = row.index().checked_sub(1) else {
                return;
            };
            let Some(id) = usize::try_from(index)
                .ok()
                .and_then(|i| pages::PAGE_IDS.get(i))
            else {
                return;
            };
            syncing.set(true);
            ctx.go(id);
            syncing.set(false);
        });
    }
    {
        let ctx = ctx.clone();
        let syncing = syncing.clone();
        btn_about.connect_clicked(move |_| {
            syncing.set(true);
            ctx.go("sobre");
            syncing.set(false);
        });
    }
    // Alt+1..5 trocam de página: dá para testar sem mouse e é um atalho útil
    // de teclado para quem abre o app no primeiro boot.
    for (i, id) in pages::PAGE_IDS.iter().enumerate() {
        let action = gio::SimpleAction::new(&format!("go-{id}"), None);
        let ctx = ctx.clone();
        let syncing = syncing.clone();
        let target = id.to_string();
        let accel = format!("<Alt>{}", i + 1);
        action.connect_activate(move |_, _| {
            syncing.set(true);
            ctx.go(&target);
            syncing.set(false);
        });
        window.add_action(&action);
        app.set_accels_for_action(&format!("win.go-{id}"), &[&accel]);
    }
    let quit = gio::SimpleAction::new("quit", None);
    let win = window.clone();
    quit.connect_activate(move |_, _| win.close());
    window.add_action(&quit);
    app.set_accels_for_action("win.quit", &["<Primary>q"]);

    // Página inicial: --page=<id> ou "inicio".
    let wanted = opts.page.as_deref().unwrap_or("inicio");
    let start = if pages::PAGE_IDS.contains(&wanted) {
        wanted
    } else {
        eprintln!(
            "roseus-welcome: página '{}' não existe; abrindo em 'inicio'",
            wanted
        );
        "inicio"
    };
    {
        let syncing = syncing.clone();
        syncing.set(true);
        ctx.go(start);
        syncing.set(false);
    }
    println!(
        "roseus-welcome {} — página inicial: {} — sistema: {}",
        env!("CARGO_PKG_VERSION"),
        start,
        os.as_ref()
            .map(|o| o.pretty.clone())
            .unwrap_or_else(|| "os-release ilegível".into())
    );

    window.present();
}

fn build_sidebar() -> gtk::ListBox {
    let list = gtk::ListBox::new();
    list.add_css_class("navigation-sidebar");
    list.set_selection_mode(gtk::SelectionMode::Single);
    list.set_show_separators(false);

    // Cabeçalho de marca no topo da barra lateral.
    let brand_box = gtk::Box::new(gtk::Orientation::Vertical, 2);
    brand_box.add_css_class("sidebar-brand");
    brand_box.set_margin_top(6);
    brand_box.set_margin_bottom(10);
    brand_box.set_margin_start(6);
    brand_box.set_margin_end(6);

    let brand_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let logo = gtk::Image::from_pixbuf(Some(&pages::brand_pixbuf(40)));
    logo.set_pixel_size(40);
    brand_row.append(&logo);

    let names = gtk::Box::new(gtk::Orientation::Vertical, 0);
    names.set_valign(gtk::Align::Center);
    // O wordmark é a assinatura da marca; a linha de baixo carrega o nome
    // falado (Roseus Linux) e a versão, em texto secundário.
    let n1 = pages::wordmark("wordmark-sidebar");
    let version = format!(
        "Roseus Linux · Centifolia {}",
        env!("CARGO_PKG_VERSION")
    );
    let n2 = gtk::Label::new(Some(&version));
    n2.add_css_class("brand-tagline");
    n2.set_xalign(0.0);
    names.append(&n1);
    names.append(&n2);
    brand_row.append(&names);
    brand_box.append(&brand_row);

    let row_brand = gtk::ListBoxRow::new();
    row_brand.set_activatable(false);
    row_brand.set_selectable(false);
    row_brand.set_child(Some(&brand_box));
    list.append(&row_brand);

    for (_id, title, icon) in pages::SECTIONS {
        let row = gtk::ListBoxRow::new();
        let b = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        b.set_margin_top(8);
        b.set_margin_bottom(8);
        b.set_margin_start(10);
        b.set_margin_end(10);
        let img = gtk::Image::from_icon_name(icon);
        img.set_pixel_size(18);
        b.append(&img);
        let lbl = gtk::Label::new(Some(title));
        lbl.set_xalign(0.0);
        b.append(&lbl);
        row.set_child(Some(&b));
        list.append(&row);
    }

    // Rodapé: identidade do sistema, discreto.
    let foot = gtk::Label::new(Some("Debian 13 trixie · Cinnamon"));
    foot.add_css_class("footer");
    foot.set_xalign(0.0);
    foot.set_margin_top(10);
    foot.set_margin_bottom(10);
    foot.set_margin_start(14);
    let row_foot = gtk::ListBoxRow::new();
    row_foot.set_activatable(false);
    row_foot.set_selectable(false);
    row_foot.set_child(Some(&foot));
    list.append(&row_foot);

    list
}

// Reexport para o módulo de páginas usar o mesmo import de gtk.
pub use gtk as gtk_reexport;

// RefCell é usado nas páginas; manter o import aqui evita repetir em cada uma.
#[allow(dead_code)]
fn _unused(_: RefCell<()>) {}
