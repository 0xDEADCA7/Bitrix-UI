"""Bundle the compiled playground and asset licenses in a single offline HTML file."""
import base64
import html
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parent
SITE = ROOT / "site"


def encode(name):
    return base64.b64encode((SITE / name).read_bytes()).decode("ascii")


def build():
    page = (SITE / "index.html").read_text(encoding="utf-8")
    style = (SITE / "style.css").read_text(encoding="utf-8")
    script = (SITE / "app.js").read_text(encoding="utf-8")
    style = style.replace("url(geist.ttf)", f"url(data:font/ttf;base64,{encode('geist.ttf')})")
    page = page.replace("mark.svg", f"data:image/svg+xml;base64,{encode('mark.svg')}")
    page = page.replace('<link rel="stylesheet" href="style.css">', f"<style>{style}</style>")
    script = script.replace("'./pkg/bitrix.js'", f"'data:text/javascript;base64,{encode('pkg/bitrix.js')}'")
    script = script.replace(
        "await wasm.default();",
        f"const bytes = Uint8Array.from(atob('{encode('pkg/bitrix_bg.wasm')}'), c => c.charCodeAt(0));"
        "await wasm.default({module_or_path: bytes});",
    )
    example=(ROOT/"src/lib.rs").read_text(encoding="utf-8").replace(
        "mod directory;", "mod directory {\n" + (ROOT/"src/directory.rs").read_text(encoding="utf-8") + "\n}")
    source=base64.b64encode(example.encode("utf-8")).decode("ascii")
    page = page.replace(
        'href="https://github.com/0xDEADCA7/Bitrix-UI/blob/main/playground/src/lib.rs" target="_blank"',
        f'href="data:text/plain;base64,{source}" download="playground.rs"',
    ).replace("Source of this screen ↗", "Download Rust source")
    notices = [ROOT.parent / "LICENSE"]
    notices.extend(sorted((ROOT.parent / "assets").glob("*.txt")))
    licenses = "\n\n".join(f"{p.name}\n{p.read_text(encoding='utf-8')}" for p in notices)
    footer = ('<details style="margin:24px"><summary>Licenses</summary>'
              f'<pre style="white-space:pre-wrap">{html.escape(licenses)}</pre></details>')
    return page.replace('<script type="module" src="app.js"></script>',
                        f'{footer}<script type="module">{script}</script>')


if __name__ == "__main__":
    Path(sys.argv[1]).write_text(build(), encoding="utf-8")
