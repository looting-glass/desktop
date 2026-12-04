"""Writes src/market/names-poe1.tsv and names-poe2.tsv: the item names behind the ids that GGG's
Currency Exchange history uses ("Metadata/Items/Currency/CurrencyModValues" is a Divine Orb).
GGG doesn't publish names for these ids, so they come from RePoE's export of the game data
(https://repoe-fork.github.io). Run it from the repository root when a league adds currency:

    python3 dev/exchange_names.py
"""

import json
import urllib.request
from pathlib import Path

SOURCES = {
    "poe1": "https://repoe-fork.github.io/base_items.min.json",
    "poe2": "https://repoe-fork.github.io/poe2/base_items.min.json",
}

# The item classes traded on each game's Currency Exchange, as its history lists them.
CLASSES = {
    "poe1": {
        "StackableCurrency", "DivinationCard", "MapFragment", "DelveStackableSocketableCurrency",
        "VaultKey",
    },
    "poe2": {
        "StackableCurrency", "SoulCore", "Support Skill Gem", "Omen", "UncutSkillGemStackable",
        "UncutReservationGemStackable", "UncutSupportGemStackable", "MapFragment",
        "PinnacleKeyStackable", "VaultKey", "AtlasCurrency", "Expedition2Logbooks", "Breachstone",
    },
}

# Every id starts with this; the tables leave it out.
PREFIX = "Metadata/Items/"


def placeholder(name: str) -> bool:
    """Names GGG leaves on items players never see: "[DNT] Not Shown To Players", "Coming Soon"."""
    return name.startswith("[") or name == "Coming Soon"


def rows(base_items: dict, classes: set[str]) -> list[tuple[str, str]]:
    """(id without the prefix, name) for each released item of the exchange's classes, by id."""
    return sorted(
        (item_id.removeprefix(PREFIX), item["name"])
        for item_id, item in base_items.items()
        if item.get("item_class") in classes
        and item.get("name")
        and not placeholder(item["name"])
        and item.get("release_state") != "unreleased"
    )


def main() -> None:
    for game, url in SOURCES.items():
        with urllib.request.urlopen(url) as reply:
            base_items = json.load(reply)
        table = rows(base_items, CLASSES[game])
        path = Path(f"src/market/names-{game}.tsv")
        path.write_text("".join(f"{item_id}\t{name}\n" for item_id, name in table))
        print(f"{path}: {len(table)} items")


if __name__ == "__main__":
    main()
