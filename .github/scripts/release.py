"""Prepares a release for the Release workflow: the version, its notes and the version bump.

    release.py VERSION_OR_MILESTONE

VERSION_OR_MILESTONE is the closed milestone's title ("0.11") or a version typed into a manual
run ("0.10.1"). Run from a full clone of main: the notes list the commits since the last tag.
This bumps Cargo.toml and Cargo.lock and adds the notes to CHANGELOG.md, unless main already
has this version (an earlier run merged the bump, then failed). Notes written by hand under
"## Unreleased" at the top of CHANGELOG.md, such as a setting users may want to change, go first
in the release's notes. It writes `version`, `tag`, `bump` and `notes` to the step outputs; the
notes are what the GitHub release and the website show.
"""

import datetime
import os
from dataclasses import dataclass
import re
import subprocess
import sys
from pathlib import Path

# Notes written by hand for the next release sit under this heading, at the top of CHANGELOG.md.
UNRELEASED = "## unreleased"

# What the notes say when a release has nothing to list.
MAINTENANCE = "Maintenance release: no new features or fixes."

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
    return "\n\n".join(blocks)


def release_notes(by_hand: str, from_commits: str) -> str:
    """A release's notes: what was written by hand first, then what the commits list."""
    return "\n\n".join(part for part in [by_hand, from_commits] if part) or MAINTENANCE


@dataclass
class Changelog:
    """CHANGELOG.md: its title line and its "## " sections (heading line, body), newest first."""

    title: str
    sections: list[tuple[str, str]]

    @classmethod
    def parse(cls, text: str) -> "Changelog":
        lines = text.replace("\r\n", "\n").split("\n")
        sections: list[tuple[str, list[str]]] = []
        for line in lines[1:]:
            if line.startswith("## "):
                sections.append((line.rstrip(), []))
            elif sections:
                sections[-1][1].append(line)
        return cls(lines[0].rstrip(), [(heading, "\n".join(body).strip()) for heading, body in sections])

    def render(self) -> str:
        blocks = [self.title] + [f"{heading}\n\n{body}" if body else heading for heading, body in self.sections]
        return "\n\n".join(blocks) + "\n"

    def take_unreleased(self) -> str:
        """Remove the "## Unreleased" section and return its notes; "" when there's none. It has
        to be the first section: one further down would end up in an older release's notes."""
        headings = [heading.lower() for heading, _ in self.sections]
        if UNRELEASED not in headings:
            return ""
        if headings.index(UNRELEASED) != 0:
            raise ValueError('"## Unreleased" has to be the first section of CHANGELOG.md')
        return self.sections.pop(0)[1]

    def add_release(self, heading: str, notes: str) -> None:
        self.sections.insert(0, (heading, notes))

    def notes_of(self, version: str) -> str:
        """The notes of release `version`, as an earlier run wrote them."""
        for heading, body in self.sections:
            if heading.startswith(f"## [{version}]"):
                return body
        raise ValueError(f"CHANGELOG.md has no notes for {version}")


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
    changelog = Changelog.parse(changelog_md.read_text())
    bump = cargo_version(cargo_toml.read_text()) != new
    try:
        if bump:
            these_notes = release_notes(changelog.take_unreleased(), notes(subjects, repo_url))
            changelog.add_release(changelog_heading(new, previous_tag, datetime.date.today(), repo_url), these_notes)
        else:
            # An earlier run wrote this release's notes, hand-written ones included.
            these_notes = changelog.notes_of(new)
    except ValueError as error:
        print(f"::error::{error}")
        return 1
    if bump:
        cargo_toml.write_text(bump_cargo_toml(cargo_toml.read_text(), new))
        cargo_lock = Path("Cargo.lock")
        cargo_lock.write_text(bump_cargo_lock(cargo_lock.read_text(), new))
        changelog_md.write_text(changelog.render())

    with open(os.environ["GITHUB_OUTPUT"], "a") as outputs:
        outputs.write(f"version={new}\ntag=v{new}\nbump={str(bump).lower()}\n")
        outputs.write(f"notes<<END_OF_NOTES\n{these_notes}\nEND_OF_NOTES\n")
    already = "" if bump else " (main already has this version: tagging it)"
    print(f"::notice::Releasing {new}, after {previous_tag}{already}")
    return 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
