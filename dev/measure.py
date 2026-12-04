"""Measures Looting Glass's memory and speed: builds the release binary, runs its measuring
sequence (LOOTINGGLASS_MEASURE, see src/measure.rs) a few times with mock replies, and prints
the medians as a Markdown table for a PR or the docs. "Total" memory is PSS on Linux and the
working set on Windows.

    python3 dev/measure.py [--runs 5] [--item dev/boots.txt]

On Linux each run gets its own empty config and state directories, so it starts with the
default settings. A measuring run leaves the instance lock and the shortcuts alone, so a
Looting Glass in the tray keeps running undisturbed.
"""

import argparse
import json
import os
import platform
import statistics
import subprocess
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
BINARY = REPO / "target" / "release" / ("lootingglass.exe" if os.name == "nt" else "lootingglass")

# (label, key in the report, field) for the table, in order.
ROWS = [
    ("Start-up", "startup_ms", None),
    ("Price check to overlay drawn", "shown_ms", None),
    ("Price check to result drawn", "result_ms", None),
    ("Idle in the tray: total", "idle", "total_kb"),
    ("Idle in the tray: private", "idle", "private_kb"),
    ("Overlay open: total", "overlay_open", "total_kb"),
    ("Overlay open: private", "overlay_open", "private_kb"),
    ("Overlay hidden again: total", "hidden", "total_kb"),
    ("Overlay hidden again: private", "hidden", "private_kb"),
    ("Opening Settings", "settings_ms", None),
    ("Opening the manual check", "manual_ms", None),
]


def run_once(item: str, offscreen: bool) -> dict:
    with tempfile.TemporaryDirectory() as home:
        env = dict(
            os.environ,
            LOOTINGGLASS_MOCK="1",
            LOOTINGGLASS_MEASURE=item,
            XDG_CONFIG_HOME=os.path.join(home, "config"),
            XDG_STATE_HOME=os.path.join(home, "state"),
        )
        if offscreen:
            # Qt draws into memory, with no windows on the screen and no compositor buffers.
            env.update(QT_QPA_PLATFORM="offscreen", LOOTINGGLASS_ALLOW_X11="1")
        try:
            out = subprocess.run([BINARY], env=env, cwd=REPO, capture_output=True, text=True, timeout=120)
        except subprocess.TimeoutExpired as e:
            raise SystemExit(f"measuring run didn't finish in {e.timeout} s")
    line = next((l for l in out.stdout.splitlines() if l.startswith("measure: ")), None)
    if out.returncode != 0 or line is None:
        raise SystemExit(f"measuring run failed:\n{out.stderr[-2000:]}")
    return json.loads(line.removeprefix("measure: "))


def value(report: dict, key: str, field: str | None) -> float | None:
    """A timing (`field` None) or one field of a memory sample; None when it wasn't measured."""
    v = report.get(key)
    if field is None:
        return v
    return v.get(field) if v else None


def shown(median: float, field: str | None) -> str:
    return f"{median / 1024:.0f} MB" if field else f"{median:.0f} ms"


def main() -> None:
    args = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    args.add_argument("--runs", type=int, default=5)
    args.add_argument("--item", default="dev/boots.txt")
    args.add_argument("--offscreen", action="store_true", help="no windows on the screen (Linux)")
    opts = args.parse_args()

    subprocess.run(["cargo", "build", "--release", "--quiet"], cwd=REPO, check=True)
    reports = [run_once(opts.item, opts.offscreen) for _ in range(opts.runs)]

    print(f"{platform.system()} {platform.release()}, {os.environ.get('XDG_CURRENT_DESKTOP', '?')}, "
          f"release build, mock replies{', off-screen' if opts.offscreen else ''}, median of {opts.runs} runs\n")
    print("| Measure | Value |\n|---|---|")
    for label, key, field in ROWS:
        values = [v for r in reports if (v := value(r, key, field)) is not None]
        print(f"| {label} | {shown(statistics.median(values), field) if values else 'n/a'} |")


if __name__ == "__main__":
    main()
