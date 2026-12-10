"""Points the Arch package at a release, for the Release workflow.

    arch_package.py PKGBUILD VERSION SHA256_FILE

SHA256_FILE is the one packaging/make-release.sh writes next to the Linux download. Only the
PKGBUILD changes: makepkg generates .SRCINFO from it.
"""

import re
import sys
from pathlib import Path


def checksum(sha256_file: str) -> str:
    """The sum from a file `sha256sum` wrote: "540dd3…  lootingglass-0.12.2-x86_64.tar.gz"."""
    match = re.match(r"([0-9a-f]{64})\s", sha256_file)
    if not match:
        raise ValueError(f"{sha256_file!r} isn't what sha256sum writes")
    return match[1]


def field(pkgbuild: str, name: str) -> re.Match:
    match = re.search(rf"^{name}=(.*)$", pkgbuild, flags=re.M)
    if not match:
        raise ValueError(f"the PKGBUILD has no {name}")
    return match


def with_field(pkgbuild: str, name: str, value: str) -> str:
    old = field(pkgbuild, name)
    return pkgbuild[: old.start(1)] + value + pkgbuild[old.end(1) :]


def release_pkgbuild(pkgbuild: str, version: str, sha256: str) -> str:
    """The PKGBUILD for release `version`. pkgrel counts fixes to one version's package, so it
    starts over at 1 with a new version and stays when the workflow is re-run."""
    if field(pkgbuild, "pkgver")[1] != version:
        pkgbuild = with_field(pkgbuild, "pkgrel", "1")
    pkgbuild = with_field(pkgbuild, "pkgver", version)
    return with_field(pkgbuild, "sha256sums", f"('{sha256}')")


def main(pkgbuild: str, version: str, sha256_file: str) -> int:
    path = Path(pkgbuild)
    try:
        path.write_text(release_pkgbuild(path.read_text(), version, checksum(Path(sha256_file).read_text())))
    except (ValueError, OSError) as error:
        print(f"::error::{error}")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
