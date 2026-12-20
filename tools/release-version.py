"""Set the tagged package version in the disposable Actions checkout."""
import re
import sys
from pathlib import Path

tag = sys.argv[1]
if not re.fullmatch(r"v(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)", tag):
    raise SystemExit("Expected a stable version tag such as v1.2.3")

# Change only the root package. Keep all dependency versions locked.
for filename in ("Cargo.toml", "Cargo.lock"):
    path = Path(filename)
    contents = path.read_text(encoding="utf-8")
    updated, count = re.subn(
        r'(?m)^name = "rustyegg"\nversion = "[^"\n]+"$',
        f'name = "rustyegg"\nversion = "{tag[1:]}"',
        contents,
    )
    if count != 1:
        raise SystemExit(f"Expected one rustyegg package in {filename}")
    path.write_text(updated, encoding="utf-8")
