// Página Sobre: marca, versão, links e licença. Os links abrem no navegador
// padrão pelo gtk::UriLauncher (nada de subprocesso com shell).
use gtk::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use gtk::gio;

use super::{action_row, group, scrollable, Ctx};

const URL_SITE: &str = "https://roseus.stella404.tech/";
const URL_REPO: &str = "https://github.com/gnustella-lab/Linux-Roseus";
const URL_ISSUES: &str = "https://github.com/gnustella-lab/Linux-Roseus/issues";

pub fn build(ctx: &Ctx) -> gtk::Widget {
    let body = gtk::Box::new(gtk::Orientation::Vertical, 20);
    body.set_margin_top(28);
    body.set_margin_bottom(32);
    body.set_margin_start(24);
    body.set_margin_end(24);

    // --- marca -------------------------------------------------------------
    let head = gtk::Box::new(gtk::Orientation::Horizontal, 18);
    let logo = gtk::Image::from_pixbuf(Some(&super::brand_pixbuf(88)));
    logo.set_pixel_size(88);
    logo.set_valign(gtk::Align::Start);
    head.append(&logo);

    let col = gtk::Box::new(gtk::Orientation::Vertical, 5);
    let name = gtk::Label::new(Some("Roseus Linux"));
    name.add_css_class("about-name");
    name.set_xalign(0.0);
    col.append(&name);

    let tag = gtk::Label::new(Some(
        "Debian trixie com Cinnamon, curadoria e identidade própria.",
    ));
    tag.add_css_class("about-tag");
    tag.set_xalign(0.0);
    tag.set_wrap(true);
    col.append(&tag);

    let ver = ctx
        .os
        .as_ref()
        .map(|o| o.pretty.clone())
        .unwrap_or_else(|| format!("Roseus Linux {}", env!("CARGO_PKG_VERSION")));
    let ver_l = gtk::Label::new(Some(&ver));
    ver_l.add_css_class("dim");
    ver_l.set_xalign(0.0);
    ver_l.set_selectable(true);
    col.append(&ver_l);

    head.append(&col);
    body.append(&head);

    // --- links -------------------------------------------------------------
    let links = group("Links", "");
    for (title, sub, url, icon) in [
        (
            "Site da Roseus",
            URL_SITE,
            URL_SITE,
            "web-browser-symbolic",
        ),
        (
            "Código-fonte",
            "github.com/gnustella-lab/Linux-Roseus",
            URL_REPO,
            "insert-text-symbolic",
        ),
        (
            "Relatar um problema",
            "github.com/gnustella-lab/Linux-Roseus/issues",
            URL_ISSUES,
            "dialog-warning-symbolic",
        ),
    ] {
        let r = action_row(title, sub);
        let btn = gtk::Button::from_icon_name(icon);
        btn.add_css_class("flat");
        btn.set_valign(gtk::Align::Center);
        btn.set_tooltip_text(Some("Abrir no navegador"));
        let ctx2 = ctx.clone();
        let url = url.to_string();
        btn.connect_clicked(move |_| {
            let launcher = gtk::UriLauncher::new(&url);
            let win = ctx2.window.clone();
            let ctx3 = ctx2.clone();
            launcher.launch(Some(&win), gio::Cancellable::NONE, move |res| {
                if let Err(e) = res {
                    ctx3.toast(&format!("Não foi possível abrir o link: {e}"));
                }
            });
        });
        r.add_suffix(&btn);
        links.add(&r);
    }
    body.append(&links);

    // --- detalhes ----------------------------------------------------------
    let det = group("Detalhes técnicos", "");
    det.add(&action_row(
        "Pacote",
        concat!("roseus-welcome ", env!("CARGO_PKG_VERSION"), " (amd64)"),
    ));
    det.add(&action_row(
        "Compilado com",
        &format!(
            "Rust · GTK {}.{}.{} · libadwaita {}.{}",
            gtk::major_version(),
            gtk::minor_version(),
            gtk::micro_version(),
            adw::major_version(),
            adw::minor_version()
        ),
    ));
    let base = ctx
        .os
        .as_ref()
        .map(|os| {
            // O PRETTY_NAME já traz o codinome entre parênteses; concatenar
            // outro parêntese aqui gera "(Centifolia) (compatível com X)".
            format!("Debian 13 trixie · {}", os.pretty)
        })
        .unwrap_or_else(|| "Debian 13 trixie".to_string());
    det.add(&action_row("Base", &base));
    det.add(&action_row("Licença", "MIT — o mesmo texto do restante do projeto."));
    body.append(&det);

    // --- licença -----------------------------------------------------------
    let lic = group("Licença", "");
    let text = gtk::Label::new(Some(
        "Copyright (c) 2026 gnustella-lab\n\n\
         Permission is hereby granted, free of charge, to any person obtaining a copy \
         of this software and associated documentation files (the \"Software\"), to deal \
         in the Software without restriction, including without limitation the rights \
         to use, copy, modify, merge, publish, distribute, sublicense, and/or sell \
         copies of the Software, and to permit persons to whom the Software is \
         furnished to do so, subject to the following conditions:\n\n\
         The above copyright notice and this permission notice shall be included in all \
         copies or substantial portions of the Software.\n\n\
         THE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR \
         IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, \
         FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE \
         AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER \
         LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, \
         OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE \
         SOFTWARE.",
    ));
    text.add_css_class("dim");
    text.set_xalign(0.0);
    text.set_wrap(true);
    text.set_margin_top(8);
    text.set_margin_bottom(10);
    text.set_margin_start(4);
    text.set_margin_end(4);
    lic.add(&text);
    body.append(&lic);

    let thanks = gtk::Label::new(Some(
        "Feita sobre o Debian. Obrigado a quem mantém o Debian, o GNOME, o Cinnamon e o Rust.",
    ));
    thanks.add_css_class("footer");
    thanks.set_xalign(0.0);
    thanks.set_wrap(true);
    body.append(&thanks);

    scrollable(&body).upcast()
}
