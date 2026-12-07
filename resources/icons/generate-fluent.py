#!/usr/bin/python3
"""Gera a camada Roseus Fluent do icon theme, a partir do Fluent System Icons.

O tema `Roseus` (mint-y-icons + paleta da distro) continua sendo a base: ele
cobre os ~900 nomes que o Cinnamon, o Nemo e o GTK pedem. Esta camada por cima
troca o desenho dos icones mais visiveis pelo Fluent System Icons, o set que o
Windows 11 usa — o mesmo estilo que o icons8 publica como
`fluent-systems-regular` / `fluent-systems-filled`.

Por que a fonte e o repositorio da Microsoft e nao o CDN do icons8:

  - licenca. O Fluent System Icons e MIT (microsoft/fluentui-system-icons):
    redistribuir dentro de uma ISO e permitido. O icons8 cobra licenca para
    uso sem atribuicao e exige um link de volta no produto; uma distro que
    remete ao icons8 no About nao e o que se quer.
  - formato. O repo da Microsoft entrega SVG; o CDN do icons8 entrega PNG.
    Um tema de icones escala melhor com SVG.
  - reproducibilidade. O pacote npm `@fluentui/svg-icons` e versionado e
    entra pelo vendor/ com hash, entao o build nao depende de rede.

O desenho e o mesmo nos dois caminhos — o icons8 so redistribui o set da
Microsoft. Nada aqui menciona marca de terceiro no produto: o tema se chama
"Roseus Fluent" e o README fala em Fluent System Icons, que e o nome do
projeto open source.

Uso:
    /usr/bin/python3 resources/icons/generate-fluent.py --fluent /tmp/flu/package/icons

O padrao procura em $FLUENT_ICONS, depois em vendor/fluent-svg-icons/icons.
"""

import argparse
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import importlib.util

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
THEME = os.path.join(ROOT, "overlay/includes.chroot/usr/share/icons/Roseus")

# Tamanho de desenho do Fluent e 24 (o `recommendedSize` do set). O GTK pede
# 16/22/24/32/48/64/96 e 2x; o Fluent so desenha 16/20/24/28/32/48, entao cada
# tamanho do tema pega o SVG mais proximo e deixa o escalonamento para o GTK.
# Escolher o tamanho nativo mais proximo (em vez de reusar 24 pra tudo) evita
# que 16px saia com traco fino demais e 48px com traco grosso demais.
SIZE_MAP = {
    16: 16,
    22: 20,
    24: 24,
    32: 32,
    48: 48,
    64: 48,
    96: 48,
}

# Cor de traco dos icones nao-simbolico. O Fluent nao declara `fill` nos SVGs,
# entao renderiza preto — invisivel no painel escuro do Roseus, e fora da
# identidade da distro. A cor e a mesma dos SVGs proprios (resources/icons/src).
COR_ROSEUS = "#e978a0"

# Os `-symbolic` ficam com `currentColor`: o GTK os tinge sozinho conforme o
# estado (normal, hover, insensitive) e o icone acompanha o tema claro/escuro.
COR_SIMBOLICO = "currentColor"

# Diretorios do tema onde a camada atua, e o arquivo de mapa que a alimenta.
CONTEXTS = ["places", "devices", "status", "actions", "categories"]

FLUENT_SIZES = (16, 20, 24, 28, 32, 48)


def load_map():
    path = os.path.join(HERE, "fluent-map.py")
    spec = importlib.util.spec_from_file_location("roseus_fluent_map", path)
    if spec is None or spec.loader is None:
        sys.exit(f"nao consegui carregar o mapa em {path}")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def find_fluent(icons_dir, base_name, want_size, style):
    """Acha o SVG do Fluent para (nome, tamanho, estilo).

    Tenta o tamanho pedido, depois os vizinhos, e por fim o outro estilo —
    um icone regular que so existe em filled e melhor que nenhum icone.
    """
    order = sorted(FLUENT_SIZES, key=lambda s: (abs(s - want_size), s))
    for size in order:
        p = os.path.join(icons_dir, f"{base_name}_{size}_{style}.svg")
        if os.path.exists(p):
            return p
    other = "filled" if style == "regular" else "regular"
    for size in order:
        p = os.path.join(icons_dir, f"{base_name}_{size}_{other}.svg")
        if os.path.exists(p):
            return p
    return None


def battery_name(level, charging):
    """Traduz battery-level-N[-charging]-symbolic para o Fluent.

    O Fluent desenha a bateria em decimos (battery_0 .. battery_10), nao em
    dezenas de porcento, e tem `battery_charge` para o estado carregando.
    """
    idx = max(0, min(10, round(level / 10)))
    if charging:
        return "battery_charge"
    return f"battery_{idx}"


def resolve(ctx, gtk_name):
    """Devolve (nome_fluent, estilo) para um nome do tema, ou (None, None)."""
    mod = load_map()
    table = mod.ALL[ctx]
    style = "filled" if gtk_name.endswith("-symbolic") else "regular"

    if gtk_name in table and table[gtk_name]:
        return table[gtk_name], style

    # bateria: mapeada por faixa, nao por nome
    if gtk_name.startswith("battery-level-") and gtk_name.endswith("-symbolic"):
        core = gtk_name[len("battery-level-"):-len("-symbolic")]
        charging = core.endswith("-charging") or core.endswith("-charged")
        num = core.split("-")[0]
        if num.isdigit():
            return battery_name(int(num), charging or core.endswith("-charged")), "filled"
    if gtk_name == "battery-full-charged-symbolic":
        return "battery_charge", "filled"

    return None, None


def tint(svg_text, cor):
    """Aplica a cor do tema ao SVG do Fluent, preservando a forma.

    O Fluent desenha com `<path d="..."/>` sem `fill`, o que o SVG interpreta
    como preto. Aqui o `fill` e injetado na raiz, que os paths herdam; paths
    que ja declarem `fill` proprio (icones de duas cores) ficam intocados.
    """
    if 'fill=' in svg_text.split(">", 1)[0]:
        return svg_text
    return svg_text.replace("<svg ", f'<svg fill="{cor}" ', 1)


def install(svg_src, dest_dir, dest_name, cor):
    os.makedirs(dest_dir, exist_ok=True)
    dest = os.path.join(dest_dir, dest_name + ".svg")
    # o tema base e cheio de symlinks (thunar -> folder, gtk-directory -> folder)
    # apontando para o PNG de outro tamanho. Escrever o SVG ao lado nao basta:
    # o link antigo continua no diretorio, aponta para um arquivo que nao existe
    # mais e o verify acusa "symlink quebrado". Por isso todo nome que este
    # diretorio ja entrega como link/png e removido antes.
    for f in os.listdir(dest_dir):
        stem, ext = os.path.splitext(f)
        if stem == dest_name and dest_name + ".svg" != f:
            os.remove(os.path.join(dest_dir, f))
    with open(svg_src, encoding="utf-8") as fh:
        texto = fh.read()
    with open(dest, "w", encoding="utf-8") as fh:
        fh.write(tint(texto, cor))
    return dest


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--fluent", default=os.environ.get(
        "FLUENT_ICONS",
        os.path.join(ROOT, "vendor/fluent-svg-icons/icons")))
    ap.add_argument("--check", action="store_true",
                    help="nao escreve: so conta o que faria e sai !=0 se faltar alvo")
    args = ap.parse_args()

    if not os.path.isdir(args.fluent):
        sys.exit(
            f"nao achei os SVGs do Fluent em {args.fluent}\n"
            "  npm pack @fluentui/svg-icons && tar xzf fluentui-svg-icons-*.tgz\n"
            "  mkdir -p vendor/fluent-svg-icons && cp -r package/icons vendor/fluent-svg-icons/\n"
            "ou aponte --fluent / FLUENT_ICONS para a pasta icons/"
        )

    escritos = 0
    faltando = []

    for ctx in CONTEXTS:
        ctx_dir = os.path.join(THEME, ctx)
        if not os.path.isdir(ctx_dir):
            continue

        # nomes que o tema realmente tem nesse contexto (todos os tamanhos)
        nomes = set()
        for sub in os.listdir(ctx_dir):
            subdir = os.path.join(ctx_dir, sub)
            if not os.path.isdir(subdir):
                continue
            for f in os.listdir(subdir):
                n, e = os.path.splitext(f)
                if e in (".png", ".svg"):
                    nomes.add(n)

        for gtk_name in sorted(nomes):
            base, style = resolve(ctx, gtk_name)
            if not base:
                continue

            for sub in os.listdir(ctx_dir):
                subdir = os.path.join(ctx_dir, sub)
                if not os.path.isdir(subdir):
                    continue
                size = sub.split("@")[0]
                if not size.isdigit():
                    continue
                want = SIZE_MAP.get(int(size))
                if want is None:
                    continue
                svg = find_fluent(args.fluent, base, want, style)
                if not svg:
                    faltando.append((ctx, gtk_name, base, style))
                    continue
                if not args.check:
                    cor = COR_SIMBOLICO if gtk_name.endswith("-symbolic") else COR_ROSEUS
                    install(svg, subdir, gtk_name, cor)
                escritos += 1

    if faltando:
        print(f"AVISO: {len(faltando)} pares sem SVG no Fluent:", file=sys.stderr)
        for f in faltando[:10]:
            print("   ", f, file=sys.stderr)

    if args.check:
        # nomes que o mapa cita mas o tema nao tem: sinal de mapa inventado,
        # nao de tema incompleto. Sem esta checagem o mapa cresce em cima de
        # memoria e o erro so aparece quando alguem procura o icone na tela.
        orfaos = []
        for ctx, tabela in load_map().ALL.items():
            ctx_dir = os.path.join(THEME, ctx)
            if not os.path.isdir(ctx_dir):
                continue
            reais = set()
            for sub in os.listdir(ctx_dir):
                d = os.path.join(ctx_dir, sub)
                if os.path.isdir(d):
                    for f in os.listdir(d):
                        reais.add(os.path.splitext(f)[0])
            for gtk_name in tabela:
                if gtk_name not in reais:
                    orfaos.append(f"{ctx}/{gtk_name}")
        if orfaos:
            print(f"AVISO: {len(orfaos)} nomes no mapa que o tema nao tem:", file=sys.stderr)
            for o in orfaos[:10]:
                print("   ", o, file=sys.stderr)
        print(f"check: {escritos} arquivos seriam escritos, {len(faltando)} sem alvo, "
              f"{len(orfaos)} nomes orfaos")
        return 1 if (faltando or orfaos) else 0

    print(f"escritos {escritos} arquivos nos contextos {', '.join(CONTEXTS)}")

    # Passada final: o tema base e uma malha de symlinks em que um nome aponta
    # para o PNG de outro nome (thunar -> folder, gtk-directory -> folder). Ao
    # trocar `folder` por SVG, todo link que terminava em folder.png morre, e o
    # verify trata link morto como falha (o GTK ignora esses icones em silencio,
    # entao o tema ficaria pela metade sem ninguem ver). Remover e o correto:
    # esses nomes ja nao tinham desenho proprio, e os que importam foram
    # recriados como SVG pela camada Fluent.
    mortos = 0
    for dirpath, _, _ in os.walk(THEME):
        for f in os.listdir(dirpath):
            p = os.path.join(dirpath, f)
            if os.path.islink(p) and not os.path.exists(p):
                os.remove(p)
                mortos += 1
    if mortos:
        print(f"removidos {mortos} symlinks que ficaram sem destino")

    return 0


if __name__ == "__main__":
    sys.exit(main())
