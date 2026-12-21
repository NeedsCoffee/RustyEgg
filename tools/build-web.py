"""Build the exact static site deployed by GitHub Pages."""
from base64 import b64encode
import shutil
import subprocess
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

target = Path("target")
subprocess.run(["cargo", "build", "--locked", "--release", "--target",
                "wasm32-unknown-unknown", "--target-dir", target], check=True)
site = target / "site"
shutil.copytree("web", site, dirs_exist_ok=True)
for path in [target / "wasm32-unknown-unknown/release/rustyegg.wasm",
             "assets/rustyegg.svg", "docs/screenshots/gameplay.png"]:
    shutil.copy2(path, site)

# Local file URLs cannot reliably load sibling modules or fetch Wasm.
# Embed every runtime asset so the extracted HTML works on its own.
def data_url(filename, mime):
    encoded = b64encode((site / filename).read_bytes()).decode("ascii")
    return f"data:{mime};base64,{encoded}"


def embed(source, reference, replacement):
    if reference not in source:
        raise ValueError(f"Missing offline asset reference to {reference}")
    return source.replace(reference, replacement)


script = (site / "game.js").read_text(encoding="utf-8")
for name, mime in [("./engine.mjs", "text/javascript"), ("gameplay.png", "image/png"),
                   ("rustyegg.wasm", "application/wasm")]:
    script = embed(script, name, data_url(name, mime))

html = (site / "index.html").read_text(encoding="utf-8")
html = embed(html, "rustyegg.svg", data_url("rustyegg.svg", "image/svg+xml"))
html = embed(html, "game.css", data_url("game.css", "text/css"))
html = embed(html, '<script type="module" src="game.js"></script>',
             f'<script type="module">{script}</script>')
with ZipFile(site / "RustyEgg-Web.zip", "w", compression=ZIP_DEFLATED) as archive:
    archive.writestr("RustyEgg.html", html)
