import unittest

from arch_package import checksum, release_pkgbuild

PKGBUILD = """\
pkgname=lootingglass-bin
_pkgname=lootingglass
pkgver=0.12.1
pkgrel=2
source=("$url/releases/download/v$pkgver/$_pkgname-$pkgver-x86_64.tar.gz")
sha256sums=('5f715f16ac7b208a85342a174622e2678e007cd290390304f95a7097bc2623f6')
"""
NEW_SUM = "540dd3e456241fcdb91ed48cbf30ad057594047cc8c2fe583868a890515377b9"


class ReleasePkgbuildTest(unittest.TestCase):
    def test_a_release_sets_the_version_and_checksum_and_starts_at_the_first_package_release(self):
        self.assertEqual(
            release_pkgbuild(PKGBUILD, "0.12.2", NEW_SUM),
            "pkgname=lootingglass-bin\n"
            "_pkgname=lootingglass\n"
            "pkgver=0.12.2\n"
            "pkgrel=1\n"
            'source=("$url/releases/download/v$pkgver/$_pkgname-$pkgver-x86_64.tar.gz")\n'
            f"sha256sums=('{NEW_SUM}')\n",
        )

    def test_a_rerun_keeps_a_fix_to_the_same_versions_package(self):
        same_sum = "5f715f16ac7b208a85342a174622e2678e007cd290390304f95a7097bc2623f6"
        self.assertEqual(release_pkgbuild(PKGBUILD, "0.12.1", same_sum), PKGBUILD)

    def test_a_pkgbuild_without_one_of_the_fields_is_refused(self):
        for field in ["pkgver", "pkgrel", "sha256sums"]:
            with self.assertRaises(ValueError, msg=field):
                release_pkgbuild(PKGBUILD.replace(f"\n{field}=", "\nother="), "0.12.2", NEW_SUM)


class ChecksumTest(unittest.TestCase):
    def test_the_sum_comes_before_the_file_name(self):
        self.assertEqual(checksum(f"{NEW_SUM}  lootingglass-0.12.2-x86_64.tar.gz\n"), NEW_SUM)

    def test_anything_else_is_refused(self):
        for text in ["", "\n", "not a checksum", NEW_SUM[:-1]]:
            with self.assertRaises(ValueError, msg=repr(text)):
                checksum(text)


if __name__ == "__main__":
    unittest.main()
