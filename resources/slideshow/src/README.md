# Capturas do slideshow

Cinco telas do Cinnamon Roseus, capturadas de uma sessão real em Xephyr
(1280x720, tema `Roseus` e icon theme `Roseus` ativos), usadas como fonte por
`scripts/gen-slideshow.py`.

| arquivo | tela | o que mostra |
| --- | --- | --- |
| `01-desktop.png` | Área de trabalho | wallpaper, painel e os ícones do tema |
| `02-menu.png` | Menu de aplicativos | menu do Cinnamon aberto, com os ícones recoloriados |
| `03-welcome.png` | Boas-vindas | `roseus-welcome` na página Início |
| `04-temas.png` | Aparência do sistema | Temas com Roseus em Aplicativos, Ícones e Área de Trabalho |
| `05-arquivos.png` | Arquivos | Nemo na pasta pessoal, com as pastas rosa |

## Como refazer

As capturas saem de uma sessão **isolada**: `HOME`, `XDG_*` e o banco do dconf
apontam para um diretório de trabalho, nunca para o usuário real. Isso não é
capricho — numa das tentativas o `dconf` do host foi escrito por engano e o
desktop do mantenedor trocou de tema. O script que faz o isolamento é o
`session3.sh` do diretório de trabalho da release; o essencial é:

```sh
export HOME=$SESS/home
export XDG_CONFIG_HOME=$SESS/home/.config
export XDG_DATA_DIRS=$SESS/share:/usr/local/share:/usr/share
export DISPLAY=:33
dbus-run-session -- cinnamon-session --session cinnamon
```

Detalhes que custaram tempo e devem ser repetidos:

- **`cinnamon-session`, não `cinnamon --replace`.** Quem pinta o papel de parede
  é o `csd-background`, que só sobe numa sessão de verdade.
- **Forçar 1280x720 com `xrandr`.** O Xephyr nasce em 1600x1200 e o Cinnamon
  reaplica esse modo ao subir; sem forçar, o painel cai fora da captura.
- **`Hidden=true` para `mintwelcome`/`mintreport`/`mintupdate`.** Eles vêm de
  `/etc/xdg/autostart` do Mint e apareceriam sobre todas as telas.
- **`ffmpeg -f x11grab` captura a raiz sem composição**, então uma janela aberta
  não aparece; use `xwd -id <janela>` para pegar a janela e componha sobre o
  desktop (foi assim que os slides 04 e 05 saíram).
- **`--os-release=<arquivo>` no `roseus-welcome`.** Sem isso o app lê o
  `os-release` do host e a tela mostra "Linux Mint 22.3" em vez de Roseus.

Depois de recapturar:

```sh
python3 scripts/gen-slideshow.py --src resources/slideshow/src
bash scripts/checks/slideshow.sh
```
