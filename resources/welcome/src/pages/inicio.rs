// Página Início: apresentação da distro, versão lida de /usr/lib/os-release e
// o botão que abre o instalador. O botão é o ÚNICO caminho do app para o
// Calamares, e ele sobe por pkexec — portanto pede senha na hora, nunca antes.
use gtk::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;

use super::{action_row, group, scrollable, Ctx};

pub fn build(ctx: &Ctx) -> gtk::Widget {
    let body = gtk::Box::new(gtk::Orientation::Vertical, 20);
    body.set_margin_top(28);
    body.set_margin_bottom(32);
    body.set_margin_start(24);
    body.set_margin_end(24);

    // --- cartão de apresentação -------------------------------------------
    let hero = gtk::Box::new(gtk::Orientation::Vertical, 10);
    hero.add_css_class("hero");

    let brand_row = gtk::Box::new(gtk::Orientation::Horizontal, 18);
    let logo = gtk::Image::from_pixbuf(Some(&super::brand_pixbuf(76)));
    logo.set_pixel_size(76);
    logo.set_valign(gtk::Align::Start);
    brand_row.append(&logo);

    let text_col = gtk::Box::new(gtk::Orientation::Vertical, 6);
    let title = gtk::Label::new(Some("Bem-vindo à Roseus Linux"));
    title.add_css_class("hero-title");
    title.set_xalign(0.0);
    title.set_wrap(true);
    text_col.append(&title);

    let sub = gtk::Label::new(Some(
        "Uma Roseus para o seu dia a dia: Debian trixie, Cinnamon e um acabamento próprio.",
    ));
    sub.add_css_class("hero-sub");
    sub.set_xalign(0.0);
    sub.set_wrap(true);
    text_col.append(&sub);

    let blurb = gtk::Label::new(Some(
        "Esta é a sessão ao vivo. Você pode explorar o sistema à vontade — nada do que \
         fizer aqui é gravado no disco até você abrir o instalador. Se o computador \
         estiver funcionando bem, instale a Roseus e leve o mesmo ambiente para o \
         disco; se não, desligue e nada muda.",
    ));
    blurb.add_css_class("hero-body");
    blurb.set_xalign(0.0);
    blurb.set_wrap(true);
    blurb.set_max_width_chars(64);
    text_col.append(&blurb);

    brand_row.append(&text_col);
    hero.append(&brand_row);

    // Pílulas com versão/codinome/base, lidas de /usr/lib/os-release.
    let pills = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    pills.set_margin_top(6);
    let version = ctx
        .os
        .as_ref()
        .map(|o| o.version_line())
        .unwrap_or_else(|| format!("{} · Centifolia", env!("CARGO_PKG_VERSION")));
    for (txt, tip) in [
        (version.as_str(), "Versão desta imagem, de /usr/lib/os-release"),
        ("Debian 13 trixie", "Base do sistema"),
        ("Cinnamon", "Ambiente gráfico"),
    ] {
        let l = gtk::Label::new(Some(txt));
        l.add_css_class("pill");
        l.set_tooltip_text(Some(tip));
        pills.append(&l);
    }
    hero.append(&pills);
    body.append(&hero);

    // --- sistema -----------------------------------------------------------
    let sys_group = group(
        "Sistema",
        "Identidade da distribuição lida em tempo de execução de /usr/lib/os-release.",
    );
    if let Some(os) = &ctx.os {
        let r = action_row("Distribuição", &os.pretty);
        let badge = gtk::Label::new(Some(if os.is_roseus() {
            "Roseus"
        } else {
            "outro sistema"
        }));
        badge.add_css_class("pill");
        r.add_suffix(&badge);
        sys_group.add(&r);

        if !os.version_id.is_empty() {
            sys_group.add(&action_row(
                "Versão",
                &if os.codename.is_empty() {
                    os.version_id.clone()
                } else {
                    format!("{} ({})", os.version_id, os.codename)
                },
            ));
        }
        if !os.id_like.is_empty() {
            sys_group.add(&action_row("Compatível com", &os.id_like));
        }
    } else {
        sys_group.add(&action_row(
            "os-release ilegível",
            "Não foi possível ler /usr/lib/os-release; a versão exibida é a do pacote.",
        ));
    }
    sys_group.add(&action_row(
        "Ambiente",
        &format!(
            "{} · GTK {}.{}.{} · libadwaita {}.{}",
            std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "desconhecido".into()),
            gtk::major_version(),
            gtk::minor_version(),
            gtk::micro_version(),
            adw::major_version(),
            adw::minor_version()
        ),
    ));
    body.append(&sys_group);

    // --- instalador --------------------------------------------------------
    let inst = group(
        "Instalar",
        "O instalador pode redimensionar partições e apagar discos. Abra apenas \
         quando quiser substituir o sistema atual pela Roseus.",
    );
    let row = action_row(
        "Instalar a Roseus no disco",
        "Abre o Calamares. A senha de administrador é pedida na hora, pelo pkexec.",
    );
    let btn = gtk::Button::with_label("Instalar a Roseus");
    btn.add_css_class("suggested-action");
    btn.set_valign(gtk::Align::Center);
    {
        let ctx = ctx.clone();
        btn.connect_clicked(move |b| {
            b.set_sensitive(false);
            match crate::system::launch_installer() {
                Ok(()) => {
                    ctx.toast("Instalador iniciado. Siga as telas do Calamares.");
                }
                Err(e) => {
                    ctx.toast(&format!("Não foi possível abrir o instalador: {e}"));
                }
            }
            b.set_sensitive(true);
        });
    }
    row.add_suffix(&btn);
    inst.add(&row);

    let alt = action_row(
        "Experimentar sem instalar",
        "Use a sessão ao vivo como está. Para reiniciar, encerre pelo menu do Cinnamon.",
    );
    inst.add(&alt);
    body.append(&inst);

    // --- primeiros passos --------------------------------------------------
    let first = group("Por onde começar", "");
    let links: [(&str, &str, &str); 3] = [
        (
            "Verificar drivers",
            "Confira se placa de vídeo, Wi-Fi e Bluetooth têm driver carregado.",
            "drivers",
        ),
        (
            "Conhecer os aplicativos",
            "Abra a loja de aplicativos e veja o que já está instalado.",
            "aplicativos",
        ),
        (
            "Aprender os atalhos",
            "Os atalhos do Cinnamon que economizam mais tempo.",
            "atalhos",
        ),
    ];
    for (t, s, target) in links {
        let r = action_row(t, s);
        let go = gtk::Button::from_icon_name("go-next-symbolic");
        go.add_css_class("flat");
        go.set_valign(gtk::Align::Center);
        go.set_tooltip_text(Some("Abrir"));
        let ctx2 = ctx.clone();
        let target = target.to_string();
        go.connect_clicked(move |_| ctx2.go(&target));
        r.add_suffix(&go);
        first.add(&r);
    }
    body.append(&first);

    let foot = gtk::Label::new(Some(
        "Roseus Linux é software livre, licenciado sob a MIT. Feita sobre o Debian, \
         sem fork de pacotes.",
    ));
    foot.add_css_class("footer");
    foot.set_xalign(0.0);
    foot.set_wrap(true);
    body.append(&foot);

    scrollable(&body).upcast()
}
