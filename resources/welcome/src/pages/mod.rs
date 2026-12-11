// Páginas do app. Cada página é construída uma vez e empilhada num
// gtk::Stack; a navegação da barra lateral só troca de página.
use std::rc::Rc;

use gtk::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;

use crate::system::OsRelease;

pub mod aplicativos;
pub mod atalhos;
pub mod drivers;
pub mod inicio;
pub mod sobre;

/// Ordem fixa das seções. O índice na barra lateral segue esta ordem (mais 1
/// por causa da linha de marca no topo).
pub const SECTIONS: &[(&str, &str, &str)] = &[
    ("inicio", "Início", "go-home-symbolic"),
    ("drivers", "Drivers", "video-display-symbolic"),
    ("aplicativos", "Aplicativos", "view-app-grid-symbolic"),
    ("atalhos", "Atalhos", "preferences-desktop-keyboard-symbolic"),
    ("sobre", "Sobre", "help-about-symbolic"),
];

pub const PAGE_IDS: &[&str] = &["inicio", "drivers", "aplicativos", "atalhos", "sobre"];

#[derive(Clone)]
pub struct Ctx {
    pub window: adw::ApplicationWindow,
    pub stack: gtk::Stack,
    pub nav: adw::NavigationPage,
    pub sidebar: gtk::ListBox,
    pub toasts: adw::ToastOverlay,
    pub os: Option<OsRelease>,
}

impl Ctx {
    /// Troca a página e mantém a barra lateral em sincronia.
    pub fn go(&self, id: &str) {
        if self.stack.child_by_name(id).is_none() {
            return;
        }
        self.stack.set_visible_child_name(id);
        // A barra lateral tem uma linha de marca no índice 0.
        if let Some(idx) = PAGE_IDS.iter().position(|p| *p == id) {
            if let Some(row) = self.sidebar.row_at_index(idx as i32 + 1) {
                self.sidebar.select_row(Some(&row));
            }
        }
        for (pid, title, _) in SECTIONS {
            if *pid == id {
                self.nav.set_title(title);
                break;
            }
        }
    }

    pub fn toast(&self, msg: &str) {
        let t = adw::Toast::new(msg);
        t.set_timeout(5);
        self.toasts.add_toast(t);
    }

}

/// Cabeçalho padrão das páginas: título grande, subtítulo e respiro.
pub fn page_header(title: &str, subtitle: &str) -> gtk::Box {
    let b = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let t = gtk::Label::new(Some(title));
    t.add_css_class("page-title");
    t.set_xalign(0.0);
    t.set_wrap(true);
    let s = gtk::Label::new(Some(subtitle));
    s.add_css_class("page-subtitle");
    s.set_xalign(0.0);
    s.set_wrap(true);
    b.append(&t);
    b.append(&s);
    b
}

/// Wordmark da marca: sempre minúsculo, com o ponto laranja do pack. O
/// ponto muda de cor por markup; o resto herda a cor e o tamanho da classe
/// CSS passada pelo chamador (wordmark-sidebar, -hero, -about).
pub fn wordmark(class: &str) -> gtk::Label {
    let l = gtk::Label::new(None);
    l.set_markup("roseus<span foreground=\"#ff6a2b\">.</span>");
    l.add_css_class("wordmark");
    l.add_css_class(class);
    l.set_xalign(0.0);
    l
}

/// Corpo rolável com clamp: nada de texto esticando em telas largas.
pub fn scrollable(child: &impl IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    let clamp = adw::Clamp::new();
    clamp.set_maximum_size(760);
    clamp.set_tightening_threshold(620);
    clamp.set_child(Some(child));

    let sc = gtk::ScrolledWindow::new();
    sc.set_hscrollbar_policy(gtk::PolicyType::Never);
    sc.set_vexpand(true);
    sc.set_child(Some(&clamp));
    sc
}

/// Ícone da marca em pixbuf, para usar em gtk::Image. Carrega do diretório de
/// dados do pacote com queda para o tema de ícones e, por último, para um
/// desenho vetorial mínimo — o app nunca fica sem logo.
pub fn brand_pixbuf(size: i32) -> gdk_pixbuf::Pixbuf {
    use gtk::gdk_pixbuf::Pixbuf;

    let size = size.max(8);
    let mut candidates: Vec<String> = Vec::new();
    // XDG_DATA_DIRS primeiro: permite rodar de uma árvore extraída do .deb
    // (teste, instalação não-padrão) sem depender de /usr/share.
    let dirs = std::env::var("XDG_DATA_DIRS")
        .unwrap_or_else(|_| "/usr/local/share:/usr/share".to_string());
    for d in dirs.split(':').filter(|d| !d.is_empty()) {
        for name in ["org.roseus.Welcome.svg", "roseus-logo.svg"] {
            candidates.push(format!("{d}/icons/hicolor/scalable/apps/{name}"));
            candidates.push(format!("{d}/icons/Roseus/scalable/apps/{name}"));
        }
    }
    candidates.push("/usr/share/pixmaps/roseus-logo.svg".into());

    for path in &candidates {
        if let Ok(pb) = Pixbuf::from_file_at_scale(path, size, size, true) {
            return pb;
        }
    }
    // Reserva: rosa concêntrica nos laranjas da marca, desenhada direto no
    // buffer RGBA (tokens: orange, orange-strong, orange-soft).
    let w = size as usize;
    let h = size as usize;
    let stride = w * 4;
    let mut buf = vec![0u8; stride * h];
    let rings: [(f64, [f64; 3]); 4] = [
        (0.46, [0xff as f64, 0x6a as f64, 0x2b as f64]),
        (0.34, [0xf2 as f64, 0x5a as f64, 0x18 as f64]),
        (0.22, [0xff as f64, 0x8a as f64, 0x57 as f64]),
        (0.10, [0xff as f64, 0xd2 as f64, 0xbc as f64]),
    ];
    let c = size as f64 / 2.0;
    for y in 0..h {
        for x in 0..w {
            let dx = (x as f64 + 0.5) - c;
            let dy = (y as f64 + 0.5) - c;
            let d = (dx * dx + dy * dy).sqrt();
            let off = y * stride + x * 4;
            for (r_frac, rgb) in rings {
                let r = size as f64 * r_frac;
                let a = ((r - d) + 0.5).clamp(0.0, 1.0);
                if a <= 0.0 {
                    continue;
                }
                let prev_a = buf[off + 3] as f64 / 255.0;
                let out_a = a + prev_a * (1.0 - a);
                for (i, src) in rgb.iter().enumerate() {
                    let dst = buf[off + i] as f64;
                    buf[off + i] = ((src * a + dst * prev_a * (1.0 - a)) / out_a)
                        .round()
                        .clamp(0.0, 255.0) as u8;
                }
                buf[off + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    let bytes = gtk::glib::Bytes::from(&buf[..]);
    Pixbuf::from_bytes(
        &bytes,
        gtk::gdk_pixbuf::Colorspace::Rgb,
        true,
        8,
        size,
        size,
        stride as i32,
    )
}

/// Cartão de preferências com título e descrição, usado nas 4 páginas.
pub fn group(title: &str, description: &str) -> adw::PreferencesGroup {
    let g = adw::PreferencesGroup::new();
    g.set_title(title);
    if !description.is_empty() {
        g.set_description(Some(description));
    }
    g
}

/// Linha de ação simples com título, subtítulo e um botão à direita.
pub fn action_row(title: &str, subtitle: &str) -> adw::ActionRow {
    let row = adw::ActionRow::new();
    row.set_title(title);
    if !subtitle.is_empty() {
        row.set_subtitle(subtitle);
    }
    row
}

/// Caixa de texto somente-leitura com a saída de um comando.
pub fn output_view(text: &str, min_height: i32) -> gtk::Frame {
    let view = gtk::TextView::new();
    view.add_css_class("diag");
    view.set_editable(false);
    view.set_cursor_visible(false);
    view.set_monospace(true);
    view.set_wrap_mode(gtk::WrapMode::WordChar);
    view.set_top_margin(8);
    view.set_bottom_margin(8);
    view.set_left_margin(10);
    view.set_right_margin(10);
    view.buffer().set_text(text);

    let sc = gtk::ScrolledWindow::new();
    sc.set_child(Some(&view));
    sc.set_min_content_height(min_height);
    sc.set_max_content_height(360);
    sc.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Automatic);

    let frame = gtk::Frame::new(None);
    frame.add_css_class("diag-frame");
    frame.set_child(Some(&sc));
    frame
}

/// Botão "copiar" que joga o texto no clipboard e avisa por toast.
pub fn copy_button(anchor: &adw::ToastOverlay, text: Rc<str>, label: &str) -> gtk::Button {
    let b = gtk::Button::with_label(label);
    b.add_css_class("flat");
    let _toasts = anchor.clone();
    b.connect_clicked(move |btn| {
        if let Some(display) = gtk::gdk::Display::default() {
            display.clipboard().set_text(&text);
        }
        btn.set_label("Copiado");
    });
    b
}

// Reexport de utilidades que os módulos usam.
pub use gtk::gdk_pixbuf;
