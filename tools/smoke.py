"""Exercise window and audio initialisation through the complete opening."""
import subprocess

with subprocess.Popen(["target/release/rustyegg"]) as game:
    try:
        status = game.wait(timeout=27)
    except subprocess.TimeoutExpired:
        game.terminate()
    else:
        raise SystemExit(f"RustyEgg exited during startup with status {status}")
