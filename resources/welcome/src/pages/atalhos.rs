// Página Atalhos: tabela curada dos atalhos do Cinnamon, com o botão que abre
// cinnamon-settings keyboard. Os aceleradores refletem o padrão do Cinnamon 6.x
// do trixie; o botão abre o editor para o usuário conferir/alterar.
use gtk::prelude::*;
use libadwaita::prelude::*;

use super::{action_row, group, page_header, scrollable, Ctx};

const SECTIONS: &[(&str, &[(&str, &str)])] = &[
    (
        "Janelas",
        &[
            ("<Alt>Tab", "Alternar entre janelas abertas"),
            ("<Shift><Alt>Tab", "Alternar na direção inversa"),
            ("<Alt>F4", "Fechar a janela ativa"),
            ("<Alt>F10", "Maximizar ou restaurar"),
            ("<Alt>F5", "Desmaximizar"),
            ("<Super>Left", "Lado esquerdo da tela"),
            ("<Super>Right", "Lado direito da tela"),
            ("<Super>Up", "Maximizar (tela inteira)"),
            ("<Super>Down", "Restaurar janela"),
            ("<Super>d", "Mostrar a área de trabalho"),
        ],
    ),
    (
        "Sessão e sistema",
        &[
            ("<Super>e", "Abrir a pasta pessoal"),
            ("<Control><Alt>t", "Abrir o terminal"),
            ("<Control><Alt>Delete", "Encerrar a sessão"),
            ("<Control><Alt>Escape", "Reiniciar o Cinnamon"),
            ("<Control><Alt>l", "Bloquear a tela"),
            ("<Super>l", "Looking Glass (diagnóstico do Cinnamon)"),
            ("<Control><Alt>F1", "Voltar ao primeiro workspace"),
        ],
    ),
    (
        "Áreas de trabalho",
        &[
            ("<Control><Alt>Left", "Área de trabalho à esquerda"),
            ("<Control><Alt>Right", "Área de trabalho à direita"),
            ("<Control><Alt>Up", "Área de trabalho acima"),
            ("<Control><Alt>Down", "Área de trabalho abaixo"),
            ("<Control><Shift><Alt>Left", "Mover a janela para a esquerda"),
            ("<Control><Shift><Alt>Right", "Mover a janela para a direita"),
        ],
    ),
    (
        "Captura e mídia",
        &[
            ("<Shift>Print", "Capturar uma área da tela"),
            ("<Control><Shift>Print", "Capturar área e copiar"),
            ("Print", "Capturar a tela inteira"),
            ("<Control><Alt>i", "Capturar área (alternativo)"),
            ("XF86AudioPlay", "Reproduzir / pausar"),
            ("XF86AudioMute", "Silenciar o áudio"),
        ],
    ),
    (
        "Neste app",
        &[
            ("<Alt>1", "Início"),
            ("<Alt>2", "Drivers"),
            ("<Alt>3", "Aplicativos"),
            ("<Alt>4", "Atalhos"),
            ("<Alt>5", "Sobre"),
            ("<Control>q", "Fechar a janela"),
        ],
    ),
];

pub fn build(ctx: &Ctx) -> gtk::Widget {
    let body = gtk::Box::new(gtk::Orientation::Vertical, 20);
    body.set_margin_top(28);
    body.set_margin_bottom(32);
    body.set_margin_start(24);
    body.set_margin_end(24);

    body.append(&page_header(
        "Atalhos",
        "Os atalhos do Cinnamon que mais economizam tempo. Todos podem ser \
         alterados em Configurações → Teclado → Atalhos.",
    ));

    let open_row = action_row(
        "Personalizar atalhos",
        "Abre o editor de atalhos do Cinnamon já na seção de teclado.",
    );
    let b = gtk::Button::with_label("Abrir configurações");
    b.add_css_class("suggested-action");
    b.set_valign(gtk::Align::Center);
    {
        let ctx = ctx.clone();
        b.connect_clicked(move |_| {
            // cinnamon-settings keyboard é o painel do editor de atalhos.
            match crate::system::launch_program(&["cinnamon-settings", "keyboard"]) {
                Ok(()) => ctx.toast("Abrindo as configurações de teclado."),
                Err(e) => ctx.toast(&format!("Não foi possível abrir: {e}")),
            }
        });
    }
    open_row.add_suffix(&b);
    let top = group("Editor do Cinnamon", "");
    top.add(&open_row);
    body.append(&top);

    for (section, rows) in SECTIONS {
        let g = group(section, "");
        for (key, desc) in rows.iter() {
            let r = action_row(desc, "");
            r.add_css_class("shortcut-row");
            // adw::ShortcutLabel só existe a partir do libadwaita 1.8; o
            // trixie traz 1.5, então o acelerador vai num Label com o estilo
            // de tecla. O texto é o mesmo acelerador GTK, só sem os glifos.
            let sl = gtk::Label::new(Some(key));
            sl.set_valign(gtk::Align::Center);
            sl.add_css_class("shortcut-key");
            sl.set_tooltip_text(Some(key));
            r.add_suffix(&sl);
            g.add(&r);
        }
        body.append(&g);
    }

    let note = action_row(
        "Atalhos que dependem do teclado",
        "Em teclados ABNT2 (o padrão da Roseus), Print e as teclas de mídia \
         podem exigir Fn. O editor do Cinnamon mostra o que está realmente \
         valendo nesta máquina.",
    );
    note.add_css_class("dim");
    body.append(&note);

    scrollable(&body).upcast()
}
