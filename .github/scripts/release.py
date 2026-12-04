"""Prepares a release for the Release workflow: the version, its notes and the version bump.

    release.py VERSION_OR_MILESTONE

VERSION_OR_MILESTONE is the closed milestone's title ("0.11") or a version typed into a manual
run ("0.10.1"). Run from a full clone of main: the notes list the commits since the last tag.
This bumps Cargo.toml and Cargo.lock and adds the notes to CHANGELOG.md, unless main already
has this version (an earlier run merged the bump, then failed). Notes written by hand under
"## Unreleased" at the top of CHANGELOG.md, such as a setting users may want to change, go first
in the release's notes. It writes `version`, `tag`,
`bump` and `notes` to the step outputs; the notes are what the GitHub release and the website
show.
"""

import datetime
import os
import re
import subprocess
import sys
from pathlib import Path

# The heading of hand-written notes for the next release, at the top of CHANGELOG.md.
UNRELEASED = "## Unreleased"

# Commit types worth a line in the notes, in the order their sections appear.
SECTIONS = {"feat": "Features", "fix": "Bug Fixes", "perf": "Performance"}

# A squash-merged PR title: "feat(settings): show how … (#74)".
COMMIT = re.compile(r"(?P<type>\w+)(?:\((?P<scope>[^)]+)\))?!?: (?P<subject>.+?)(?: \(#(?P<pr>\d+)\))?")


def version(name: str) -> str:
    """The version a milestone or manual run releases: "0.11" is 0.11.0, "v0.10.1" is 0.10.1."""
    match = re.fullmatch(r"v?(\d+)\.(\d+)(?:\.(\d+))?", name.strip())
    if not match:
        raise ValueError(f"{name!r} isn't a version: name the milestone like 0.11 or 0.11.1")
    major, minor, patch = match.groups()
    return f"{major}.{minor}.{patch or 0}"


def check_newer(new: str, previous_tag: str) -> None:
    """Refuse a version that isn't after the last release, before anything is changed."""
    parts = lambda v: tuple(int(n) for n in v.removeprefix("v").split("."))
    if parts(new) <= parts(previous_tag):
        raise ValueError(f"{new} isn't newer than the last release, {previous_tag}")


def notes(subjects: list[str], repo_url: str) -> str:
    """Release notes from commit subjects, newest first: features, fixes and performance work.
    Other commits (docs, ci, chore, refactor) aren't listed."""
    lines = {section: [] for section in SECTIONS.values()}
    for subject in subjects:
        commit = COMMIT.fullmatch(subject)
        if not commit or commit["type"] not in SECTIONS:
            continue
        scope = f"**{commit['scope']}:** " if commit["scope"] else ""
        pr = f" ([#{commit['pr']}]({repo_url}/pull/{commit['pr']}))" if commit["pr"] else ""
        lines[SECTIONS[commit["type"]]].append(f"* {scope}{commit['subject']}{pr}")
    blocks = [f"### {section}\n\n" + "\n".join(items) for section, items in lines.items() if items]
    return "\n\n".join(blocks) or "Maintenance release: no new features or fixes."


def unreleased(current: str) -> tuple[str, str]:
    """The hand-written notes under "## Unreleased" at the top of CHANGELOG.md, and the changelog
    without that section. ("", current) when there is none."""
    title, _, rest = current.partition("\n")
    rest = rest.lstrip()
    if not rest.startswith(UNRELEASED + "\n"):
        return "", current
    section, _, older = rest.removeprefix(UNRELEASED).partition("\n## ")
    return section.strip(), f"{title}\n\n## {older}" if older else f"{title}\n"


def top_release(current: str) -> str:
    """The notes of the newest release in CHANGELOG.md, without its heading."""
    _, _, rest = current.partition("\n## ")
    _, _, body = rest.partition("\n")
    return body.partition("\n## ")[0].strip()


def changelog(current: str, heading: str, notes: str) -> str:
    """CHANGELOG.md with a release added on top, under the "# Changelog" title."""
    title, _, older = current.partition("\n")
    return f"{title}\n\n{heading}\n\n{notes}\n\n{older.lstrip()}"


def changelog_heading(version: str, previous_tag: str, day: datetime.date, repo_url: str) -> str:
    return f"## [{version}]({repo_url}/compare/{previous_tag}...v{version}) ({day.isoformat()})"


def cargo_version(cargo_toml: str) -> str:
    """The [package] version, the first `version =` line."""
    return re.search(r'^version = "([^"]*)"', cargo_toml, flags=re.M)[1]


def bump_cargo_toml(text: str, version: str) -> str:
    return re.sub(r'^version = "[^"]*"', f'version = "{version}"', text, count=1, flags=re.M)


def bump_cargo_lock(text: str, version: str) -> str:
    """Our own entry in Cargo.lock."""
    return re.sub(r'(name = "lootingglass"\nversion = )"[^"]*"', rf'\g<1>"{version}"', text, count=1)


def git(*args: str) -> str:
    return subprocess.run(["git", *args], check=True, capture_output=True, text=True).stdout


def main(name: str) -> int:
    repo_url = f"{os.environ['GITHUB_SERVER_URL']}/{os.environ['GITHUB_REPOSITORY']}"
    try:
        new = version(name)
        previous_tag = git("describe", "--tags", "--abbrev=0").strip()
        check_newer(new, previous_tag)
        subjects = git("log", f"{previous_tag}..HEAD", "--format=%s").splitlines()
    except ValueError as error:
        print(f"::error::{error}")
        return 1
    except subprocess.CalledProcessError as error:
        print(f"::error::git {' '.join(error.cmd[1:])} failed: {error.stderr.strip()}")
        return 1
    cargo_toml = Path("Cargo.toml")
    changelog_md = Path("CHANGELOG.md")
    bump = cargo_version(cargo_toml.read_text()) != new
    if bump:
        cargo_toml.write_text(bump_cargo_toml(cargo_toml.read_text(), new))
        cargo_lock = Path("Cargo.lock")
        cargo_lock.write_text(bump_cargo_lock(cargo_lock.read_text(), new))
        by_hand, current = unreleased(changelog_md.read_text())
        release_notes = "\n\n".join(filter(None, [by_hand, notes(subjects, repo_url)]))
        heading = changelog_heading(new, previous_tag, datetime.date.today(), repo_url)
        changelog_md.write_text(changelog(current, heading, release_notes))
    else:
        # An earlier run wrote this release's notes, hand-written ones included.
        release_notes = top_release(changelog_md.read_text())

    with open(os.environ["GITHUB_OUTPUT"], "a") as outputs:
        outputs.write(f"version={new}\ntag=v{new}\nbump={str(bump).lower()}\n")
        outputs.write(f"notes<<END_OF_NOTES\n{release_notes}\nEND_OF_NOTES\n")
    already = "" if bump else " (main already has this version: tagging it)"
    print(f"::notice::Releasing {new}, after {previous_tag}{already}")
    return 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
