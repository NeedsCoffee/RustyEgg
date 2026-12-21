"""Build the exact static site deployed by GitHub Pages."""
import shutil
import subprocess
from pathlib import Path

target = Path("target")
subprocess.run(["cargo", "build", "--locked", "--release", "--target",
                "wasm32-unknown-unknown", "--target-dir", target], check=True)
site = target / "site"
shutil.copytree("web", site, dirs_exist_ok=True)
for path in [target / "wasm32-unknown-unknown/release/rustyegg.wasm",
             "assets/rustyegg.svg", "docs/screenshots/gameplay.png"]:
    shutil.copy2(path, site)
