import datetime
import unittest

from release import bump_cargo_lock, bump_cargo_toml, cargo_version, changelog, changelog_heading, check_newer, notes, top_release, unreleased, version

REPO = "https://github.com/looting-glass/desktop"


class VersionTest(unittest.TestCase):
    def test_a_milestone_name_is_a_minor_release(self):
        self.assertEqual(version("0.11"), "0.11.0")

    def test_a_full_version_is_kept(self):
        self.assertEqual(version("0.10.1"), "0.10.1")
        self.assertEqual(version(" v1.2.3 "), "1.2.3")

    def test_other_names_are_refused(self):
        for name in ["", "Next", "0.11-beta", "1", "0.11.0.1"]:
            with self.assertRaises(ValueError, msg=name):
                version(name)


class CheckNewerTest(unittest.TestCase):
    def test_the_next_versions_pass(self):
        for new in ["0.10.1", "0.11.0", "1.0.0"]:
            check_newer(new, "v0.10.0")

    def test_a_released_or_older_version_is_refused(self):
        for new in ["0.10.0", "0.9.9"]:
            with self.assertRaises(ValueError, msg=new):
                check_newer(new, "v0.10.0")

    def test_versions_compare_as_numbers(self):
        check_newer("0.10.0", "v0.9.3")


class NotesTest(unittest.TestCase):
    def test_features_and_fixes_from_the_0_10_0_commits(self):
        subjects = [
            "chore(main): release 0.10.0 (#69)",
            "fix(overlay): follow the cursor while dragged, and move between monitors (#77)",
            "docs: generate the supported desktops table from the providers (#76)",
            "feat(settings): show how Looting Glass works with this desktop (#74)",
            "ci: release automatically when a milestone's last issue is closed (#72)",
            "docs: explain why GNOME isn't supported",
            "refactor(linux): choose platform backends by capability (#65)",
        ]
        self.assertEqual(
            notes(subjects, REPO),
            "### Features\n\n"
            f"* **settings:** show how Looting Glass works with this desktop ([#74]({REPO}/pull/74))\n\n"
            "### Bug Fixes\n\n"
            f"* **overlay:** follow the cursor while dragged, and move between monitors ([#77]({REPO}/pull/77))",
        )

    def test_a_commit_without_scope_or_pr(self):
        self.assertEqual(notes(["perf: parse items faster"], REPO), "### Performance\n\n* parse items faster")

    def test_nothing_to_list(self):
        self.assertEqual(notes(["docs: typo", "not a conventional commit"], REPO), "Maintenance release: no new features or fixes.")


class BumpTest(unittest.TestCase):
    def test_changelog_gets_the_release_on_top(self):
        current = "# Changelog\n\n## [0.10.0](link) (2026-11-28)\n\n### Features\n"
        self.assertEqual(
            changelog(current, changelog_heading("0.11.0", "v0.10.0", datetime.date(2026, 12, 20), REPO), "### Features\n\n* new"),
            f"# Changelog\n\n## [0.11.0]({REPO}/compare/v0.10.0...v0.11.0) (2026-12-20)\n\n### Features\n\n* new\n\n"
            "## [0.10.0](link) (2026-11-28)\n\n### Features\n",
        )

    def test_unreleased_notes_are_taken_out_of_the_changelog(self):
        current = "# Changelog\n\n## Unreleased\n\n### Upgrading\n\n* raise it\n\n## [0.10.0](link) (2026-11-28)\n\n### Features\n"
        self.assertEqual(
            unreleased(current),
            ("### Upgrading\n\n* raise it", "# Changelog\n\n## [0.10.0](link) (2026-11-28)\n\n### Features\n"),
        )

    def test_no_unreleased_section(self):
        current = "# Changelog\n\n## [0.10.0](link) (2026-11-28)\n\n### Features\n"
        self.assertEqual(unreleased(current), ("", current))

    def test_top_release_is_the_newest_releases_notes(self):
        current = "# Changelog\n\n## [0.11.0](link) (2026-12-20)\n\n### Upgrading\n\n* raise it\n\n### Features\n\n* new\n\n## [0.10.0](link) (2026-11-28)\n\n### Features\n\n* old\n"
        self.assertEqual(top_release(current), "### Upgrading\n\n* raise it\n\n### Features\n\n* new")

    def test_cargo_toml_changes_only_the_package_version(self):
        toml = '[package]\nname = "lootingglass"\nversion = "0.10.0"\n\n[dependencies]\nversion = "9"\n'
        self.assertEqual(cargo_version(toml), "0.10.0")
        self.assertEqual(bump_cargo_toml(toml, "0.11.0"), toml.replace('"0.10.0"', '"0.11.0"'))

    def test_cargo_lock_changes_only_our_entry(self):
        lock = 'name = "log"\nversion = "0.4.0"\n\n[[package]]\nname = "lootingglass"\nversion = "0.10.0"\n'
        self.assertEqual(bump_cargo_lock(lock, "0.11.0"), lock.replace('"0.10.0"', '"0.11.0"'))


if __name__ == "__main__":
    unittest.main()
