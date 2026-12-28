"""Build a standalone binary with a size-optimised Rust standard library."""
import argparse
import os
from pathlib import Path
import subprocess


def build(target=None, *, native_windows=False, linux_console=False):
    """Build an isolated target profile and return its release directory."""
    toolchain = "+" + os.environ.get("RUSTYEGG_NIGHTLY", "nightly")
    if target is None:
        target = subprocess.check_output(
            ["rustc", toolchain, "--print", "host-tuple"], text=True
        ).strip()
    if native_windows and "-windows-" not in target:
        raise SystemExit("--native-windows requires a Windows target")
    if linux_console and "-linux-" not in target:
        raise SystemExit("--linux-console requires a Linux target")
    output = Path("target/minimal-native" if native_windows else "target/minimal")
    if linux_console:
        output = Path("target/minimal-console")
    # Use an explicit target so panic and diagnostic options only affect
    # shipped code. Cargo's build scripts still need the host runtime.
    flags = "-Zunstable-options -Cpanic=immediate-abort -Zlocation-detail=none"
    # The minimal Linux build aborts immediately and does not unwind on panic.
    if target == "x86_64-unknown-linux-gnu":
        flags += " -Cforce-unwind-tables=no"
    subprocess.run([
        "cargo", toolchain, "build", "--release", "--locked",
        *(["--no-default-features"] if native_windows or linux_console else []),
        *(["--features", "console"] if linux_console else []),
        "-Zbuild-std=std,panic_abort", "-Zbuild-std-features=",
        "--target", target, "--target-dir", output,
    ], env={**os.environ, "RUSTFLAGS": flags}, check=True)
    return output / target / "release"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", help="Rust target triple (defaults to the host)")
    backend = parser.add_mutually_exclusive_group()
    backend.add_argument("--native-windows", action="store_true",
                        help="use the Win32 window, file and WASAPI backend")
    backend.add_argument("--linux-console", action="store_true",
                         help="use the Linux DRM/KMS console backend")
    args = parser.parse_args()
    print(build(args.target, native_windows=args.native_windows, linux_console=args.linux_console))
