// Paleta Roseus aplicada por CSS provider (não widget por widget).
//
// O libadwaita 1.5 aceita os named colors do GTK4: definir @define-color
// antes das regras faz `@accent_bg_color`, `@window_bg_color` etc. apontarem
// para a paleta da distro em qualquer widget, inclusive nos que vêm de
// bibliotecas. As cores vêm de scripts/gen-assets.py (CONTRACT.md).
use gtk::gdk;
use libadwaita as adw;
const CSS: &str = r#"
/* ---- paleta Roseus -------------------------------------------------- */
@define-color PLUM_DARK  #1a0f16;
@define-color PLUM       #3a1d2d;
@define-color ROSE_DEEP  #8e2f5a;
@define-color ROSE       #e978a0;
@define-color ROSE_LIGHT #ffc4d6;
@define-color CREAM      #f7f0f2;
@define-color MUTED      #c4a0b2;

/* Cores do libadwaita mapeadas para a paleta. Tudo que o toolkit desenha
   (botões, entradas, listas, diálogos) sai daqui. */
@define-color window_bg_color        @PLUM_DARK;
@define-color window_fg_color        @CREAM;
@define-color view_bg_color          #24141d;
@define-color view_fg_color          @CREAM;
@define-color headerbar_bg_color     #241420;
@define-color headerbar_fg_color     @CREAM;
@define-color headerbar_border_color #3a1d2d;
@define-color headerbar_backdrop_color @PLUM_DARK;
@define-color headerbar_shade_color  rgba(0, 0, 0, 0.36);
@define-color sidebar_bg_color       #22131b;
@define-color sidebar_fg_color       @CREAM;
@define-color sidebar_backdrop_color @PLUM_DARK;
@define-color sidebar_shade_color    rgba(0, 0, 0, 0.36);
@define-color secondary_sidebar_bg_color @PLUM_DARK;
@define-color secondary_sidebar_fg_color @CREAM;
@define-color card_bg_color          #2d1725;
@define-color card_fg_color          @CREAM;
@define-color card_shade_color       rgba(0, 0, 0, 0.4);
@define-color dialog_bg_color        #24141d;
@define-color dialog_fg_color        @CREAM;
@define-color popover_bg_color       #2d1725;
@define-color popover_fg_color       @CREAM;
@define-color accent_bg_color        @ROSE_DEEP;
@define-color accent_fg_color        #ffffff;
@define-color accent_color           @ROSE;
@define-color destructive_bg_color   #8e2f5a;
@define-color destructive_fg_color   #ffffff;
@define-color destructive_color      @ROSE;
@define-color success_bg_color       #2f6f52;
@define-color success_fg_color       #ffffff;
@define-color success_color          #7fd4a8;
@define-color warning_bg_color       #8a5a1f;
@define-color warning_fg_color       #ffffff;
@define-color warning_color          #e9b06a;
@define-color error_bg_color         #a13350;
@define-color error_fg_color         #ffffff;
@define-color error_color            #ff8fa8;
@define-color borders                #3a1d2d;
@define-color shade_color            rgba(0, 0, 0, 0.36);
@define-color scrollbar_outline_color rgba(0, 0, 0, 0.5);

/* ---- barra lateral -------------------------------------------------- */
.sidebar-brand { }
.brand-name { font-weight: 700; font-size: 1.02em; color: @CREAM; }

list.navigation-sidebar {
  background: transparent;
  padding: 6px 8px;
}
list.navigation-sidebar > row {
  border-radius: 8px;
  margin: 1px 0;
  color: @MUTED;
  transition: background-color 120ms ease, color 120ms ease;
}
list.navigation-sidebar > row:hover {
  background-color: alpha(@ROSE, 0.10);
  color: @CREAM;
}
list.navigation-sidebar > row:selected {
  background-color: alpha(@ROSE, 0.18);
  color: @ROSE_LIGHT;
  box-shadow: inset 3px 0 0 @ROSE;
}
list.navigation-sidebar > row:selected label { font-weight: 600; }

/* ---- cabeçalho das páginas ----------------------------------------- */
.page-title { font-size: 1.75em; font-weight: 800; color: @CREAM; }
.page-subtitle { color: @MUTED; font-size: 1.02em; }
.section-title { font-weight: 700; color: @ROSE_LIGHT; }
.footer { color: @MUTED; font-size: 0.86em; }
.mono { font-family: "Fira Code", "DejaVu Sans Mono", monospace; font-size: 0.88em; }
.dim { color: @MUTED; }

/* ---- cartão de apresentação (Início) -------------------------------- */
.hero {
  background-image: linear-gradient(135deg, #2b1522 0%, #3a1d2d 55%, #52203a 100%);
  border: 1px solid alpha(@ROSE, 0.22);
  border-radius: 16px;
  padding: 26px 28px;
}
.hero-title { font-size: 2.1em; font-weight: 800; color: @CREAM; }
.hero-sub { color: @ROSE_LIGHT; font-size: 1.06em; }
.hero-body { color: @MUTED; }

/* ---- pílulas de versão ---------------------------------------------- */
.pill {
  background-color: alpha(@ROSE, 0.14);
  color: @ROSE_LIGHT;
  border-radius: 999px;
  padding: 3px 11px;
  font-size: 0.84em;
  font-weight: 600;
}

/* ---- botões de destaque --------------------------------------------- */
button.suggested-action {
  background-image: linear-gradient(180deg, @ROSE_DEEP 0%, #7a2549 100%);
  border: 1px solid alpha(@ROSE_LIGHT, 0.28);
  color: #ffffff;
  font-weight: 600;
}
button.suggested-action:hover {
  background-image: linear-gradient(180deg, #a33a68 0%, #8e2f5a 100%);
}

/* ---- blocos de saída de diagnóstico --------------------------------- */
textview.diag, .diag-frame {
  background-color: #150c12;
  color: @CREAM;
  border-radius: 10px;
  border: 1px solid alpha(@ROSE, 0.16);
}
.diag-frame { padding: 10px 12px; }

/* ---- tabela de atalhos ---------------------------------------------- */
.shortcut-row { padding: 7px 2px; }
.shortcut-key {
  background-color: alpha(@CREAM, 0.07);
  border: 1px solid alpha(@ROSE, 0.28);
  border-radius: 6px;
  padding: 2px 8px;
  font-family: "Fira Code", "DejaVu Sans Mono", monospace;
  font-size: 0.86em;
  color: @ROSE_LIGHT;
}
.shortcut-desc { color: @CREAM; }

/* ---- Sobre ----------------------------------------------------------- */
.about-name { font-size: 1.6em; font-weight: 800; color: @CREAM; }
.about-tag { color: @ROSE_LIGHT; }
.link-button { color: @ROSE; }
"#;

pub fn install() {
    let Some(display) = gdk::Display::default() else {
        return;
    };
    let provider = gtk::CssProvider::new();
    // load_from_data está deprecado a partir do GTK 4.12 em favor de
    // load_from_string, mas o piso do pacote é libgtk-4-1 >= 4.10 (trixie):
    // o build usa a feature v4_10 e a chamada antiga funciona nos dois.
    #[allow(deprecated)]
    provider.load_from_data(CSS);
    gtk::style_context_add_provider_for_display(
        &display,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_USER,
    );

    // A paleta é escura por desenho: força o esquema escuro para que os
    // widgets do libadwaita não misturem branco do tema do sistema.
    adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark);
}
