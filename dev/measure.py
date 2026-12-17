"""Measures Looting Glass's memory and speed: builds the release binary, runs its measuring
sequence (LOOTINGGLASS_MEASURE, see src/measure.rs) a few times with mock replies, and prints
the medians as a Markdown table for a PR or the docs. "Total" memory is PSS on Linux and the
working set on Windows.

    python3 dev/measure.py [--runs 5] [--item dev/boots.txt] [--repeat 200] [--real DIR] [--offscreen]

docs/development.md ("Measuring memory and speed") explains the options and what each number
is. On Linux each run gets its own empty config and state directories, so it starts with the
default settings.
"""

import argparse
import json
import os
import platform
import signal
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
    ("After the repeated checks: total", "after_repeats", "total_kb"),
    ("After the repeated checks: private", "after_repeats", "private_kb"),
]


def run_once(item: str, repeat: int, real: str | None, offscreen: bool) -> dict:
    with tempfile.TemporaryDirectory() as home:
        env = dict(
            os.environ,
            LOOTINGGLASS_MEASURE=item,
            LOOTINGGLASS_MEASURE_REPEAT=str(repeat),
            XDG_CONFIG_HOME=os.path.join(home, "config"),
            XDG_STATE_HOME=os.path.join(home, "state"),
        )
        if real:
            env["LOOTINGGLASS_HTTP_CACHE"] = os.path.abspath(real)
        else:
            env["LOOTINGGLASS_MOCK"] = "1"
        if offscreen:
            # Qt draws into memory, with no windows on the screen and no compositor buffers.
            env.update(QT_QPA_PLATFORM="offscreen", LOOTINGGLASS_ALLOW_X11="1")
        try:
            out = subprocess.run([BINARY], env=env, cwd=REPO, capture_output=True, text=True, timeout=120 + 15 * repeat)
        except subprocess.TimeoutExpired as e:
            raise SystemExit(f"measuring run didn't finish in {e.timeout} s")
    line = next((l for l in out.stdout.splitlines() if l.startswith("measure: ")), None)
    if out.returncode != 0 or line is None:
        raise SystemExit(failed_run(out.returncode, out.stdout, out.stderr))
    return json.loads(line.removeprefix("measure: "))


def failed_run(returncode: int, stdout: str, stderr: str) -> str:
    """Why a measuring run gave no report: how it ended, then the end of its output and its log.
    A run that exits cleanly without its report can only explain itself there."""
    message = f"measuring run {how_it_ended(returncode)}."
    for name, text in [("output", stdout), ("log", stderr)]:
        if text.strip():
            message += f"\nThe end of its {name}:\n{text[-2000:]}"
    return message


def how_it_ended(returncode: int) -> str:
    """How a measuring run without a report ended, from its exit status. On Linux and macOS a
    negative status is the signal that killed it (-11 is SIGSEGV). A status past 255 can only come
    from Windows, where a crash is an NTSTATUS such as 0xc0000005 (access violation), which reads
    best in hex."""
    if returncode < 0:
        try:
            return f"was killed by {signal.Signals(-returncode).name}"
        except ValueError:
            return f"was killed by signal {-returncode}"
    if returncode > 0xFF:
        return f"exited with {returncode:#x}"
    if returncode:
        return f"exited with code {returncode}"
    return "exited without its report"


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
    args.add_argument("--repeat", type=int, default=0)
    args.add_argument("--real", metavar="DIR")
    args.add_argument("--offscreen", action="store_true", help="no windows on the screen (Linux)")
    opts = args.parse_args()

    subprocess.run(["cargo", "build", "--release", "--quiet"], cwd=REPO, check=True)
    if opts.real and not any(Path(opts.real).glob("*.json")):
        # This run records the replies, over the network: its times and memory aren't typical.
        print("Recording real replies (this run isn't counted)…")
        run_once(opts.item, 0, opts.real, opts.offscreen)
    reports = [run_once(opts.item, opts.repeat, opts.real, opts.offscreen) for _ in range(opts.runs)]

    replies = "real replies (recorded)" if opts.real else "mock replies"
    print(f"{platform.system()} {platform.release()}, {os.environ.get('XDG_CURRENT_DESKTOP', '?')}, "
          f"release build, {replies}{', off-screen' if opts.offscreen else ''}, median of {opts.runs} runs\n")
    print("| Measure | Value |\n|---|---|")
    for label, key, field in ROWS:
        values = [v for r in reports if (v := value(r, key, field)) is not None]
        print(f"| {label} | {shown(statistics.median(values), field) if values else 'n/a'} |")
    for label, part in [("Private memory per extra check", "all"), ("… in the second half of them", "late")]:
        trends = [r["growth"][part] for r in reports if r.get("growth") and r["growth"][part]]
        if trends:
            growth = statistics.median(t["kb_per_check"] for t in trends)
            fit = statistics.median(t["fit"] for t in trends)
            print(f"| {label} (fit R²) | {growth:+.1f} KB ({fit:.2f}) |")


if __name__ == "__main__":
    main()
