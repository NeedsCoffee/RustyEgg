"""Build the exact static site deployed by GitHub Pages."""
from base64 import b64encode
import argparse
import gzip
import shutil
import subprocess
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

target = Path("target")
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--minimal", action="store_true", help="rebuild std with nightly Rust")
if parser.parse_args().minimal:
    from build_minimal import build
    release = build("wasm32-unknown-unknown")
else:
    subprocess.run(["cargo", "build", "--locked", "--release",
                    "--config", 'profile.release.opt-level="s"', "--target",
                    "wasm32-unknown-unknown", "--target-dir", target], check=True)
    release = target / "wasm32-unknown-unknown/release"
site = target / "site"
shutil.copytree("web", site, dirs_exist_ok=True)
for path in [release / "rustyegg.wasm",
             "assets/rustyegg.svg", "docs/screenshots/gameplay.png"]:
    shutil.copy2(path, site)

# Local file URLs cannot reliably load sibling modules or fetch Wasm.
# Embed every runtime asset so the extracted HTML works on its own.
def data_url(filename, mime):
    """Encode a site asset, compressing only the offline Wasm payload."""
    data = (site / filename).read_bytes()
    if mime == "application/gzip":
        data = gzip.compress(data, compresslevel=9, mtime=0)
    encoded = b64encode(data).decode("ascii")
    return f"data:{mime};base64,{encoded}"


def embed(source, reference, replacement):
    """Fail packaging if a renamed asset would leave an external dependency."""
    if reference not in source:
        raise ValueError(f"Missing offline asset reference to {reference}")
    return source.replace(reference, replacement)


script = (site / "game.js").read_text(encoding="utf-8")
for name, mime in [("./engine.mjs", "text/javascript"), ("gameplay.png", "image/png"),
                   ("rustyegg.wasm", "application/gzip")]:
    script = embed(script, name, data_url(name, mime))

html = (site / "index.html").read_text(encoding="utf-8")
html = embed(html, "rustyegg.svg", data_url("rustyegg.svg", "image/svg+xml"))
html = embed(html, "game.css", data_url("game.css", "text/css"))
html = embed(html, '<script type="module" src="game.js"></script>',
             f'<script type="module">{script}</script>')
with ZipFile(site / "RustyEgg-Web.zip", "w", compression=ZIP_DEFLATED) as archive:
    archive.writestr("RustyEgg.html", html)
