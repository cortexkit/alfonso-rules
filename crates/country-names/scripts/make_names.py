#!/usr/bin/env python3
"""Writes the names of countries in src/names/ from a folder with Unicode's CLDR.

    python3 crates/country-names/scripts/make_names.py <folder>

The folder is the unpacked npm package `cldr-localenames-full`, or the folder of that name in a release of
https://github.com/unicode-org/cldr-json. It has a `package.json` and a `main`. This script downloads nothing. It takes the
plain names unchanged, and stops without writing anything if something in the folder isn't as it expects it.
"""

import json
import sys
from pathlib import Path

# The name of each file here, and the folder in `main` from which it's made.
LANGUAGES = {
    "en": "en",
    "tr": "tr",
    "es": "es",
    "de": "de",
    "fr": "fr",
    "zh_hans": "zh-Hans",
}

# Every officially assigned two-letter code of ISO 3166-1.
ASSIGNED = """
    AD AE AF AG AI AL AM AO AQ AR AS AT AU AW AX AZ BA BB BD BE BF BG BH BI BJ BL BM BN BO BQ BR BS BT BV BW BY BZ CA
    CC CD CF CG CH CI CK CL CM CN CO CR CU CV CW CX CY CZ DE DJ DK DM DO DZ EC EE EG EH ER ES ET FI FJ FK FM FO FR GA
    GB GD GE GF GG GH GI GL GM GN GP GQ GR GS GT GU GW GY HK HM HN HR HT HU ID IE IL IM IN IO IQ IR IS IT JE JM JO JP
    KE KG KH KI KM KN KP KR KW KY KZ LA LB LC LI LK LR LS LT LU LV LY MA MC MD ME MF MG MH MK ML MM MN MO MP MQ MR MS
    MT MU MV MW MX MY MZ NA NC NE NF NG NI NL NO NP NR NU NZ OM PA PE PF PG PH PK PL PM PN PR PS PT PW PY QA RE RO RS
    RU RW SA SB SC SD SE SG SH SI SJ SK SL SM SN SO SR SS ST SV SX SY SZ TC TD TF TG TH TJ TK TL TM TN TO TR TT TV TW
    TZ UA UG UM US UY UZ VA VC VE VG VI VN VU WF WS YE YT ZA ZM ZW
""".split()

# Kosovo has no official code. `XK` is what everybody uses, the services that guess a place by a network's address, too.
ALSO = ["XK"]

# What CLDR names besides, and what isn't a country with a code of its own: islands that belong to one, groups of countries, and codes for tests.
LEFT_OUT = "AC CP CQ DG EA EU EZ IC QO TA UN XA XB ZZ".split()


def names(folder: Path, language: str) -> dict[str, str]:
    """The plain names of one language by their codes. CLDR gives other forms as `GB-alt-short`, and those stay out."""
    text = (folder / "main" / language / "territories.json").read_text(encoding="utf-8")
    all_names = json.loads(text)["main"][language]["localeDisplayNames"]["territories"]
    wanted = set(ASSIGNED + ALSO)
    found = {code for code in all_names if len(code) == 2}
    if missing := wanted - found:
        sys.exit(f"{language}: no name for {sorted(missing)}")
    if new := found - wanted - set(LEFT_OUT):
        sys.exit(f"{language}: {sorted(new)} is new; add it to ASSIGNED or to LEFT_OUT")
    chosen = {code: all_names[code] for code in sorted(wanted)}
    for code, name in chosen.items():
        if name != name.strip() or not name.isprintable() or not name or name == code:
            sys.exit(f"{language}: {code} has the name {name!r}")
    return chosen


def source(version: str, language: str, chosen: dict[str, str]) -> str:
    """The file in Rust, as `cargo fmt` leaves it."""
    lines = [
        "// Written by scripts/make_names.py. Don't change it by hand.",
        f"// From cldr-localenames-full {version}, main/{language}/territories.json.",
        "// Copyright © Unicode, Inc. SPDX-License-Identifier: Unicode-3.0. See ../../LICENSE-UNICODE.",
        "",
        "pub(crate) static NAMES: &[(&str, &str)] = &[",
    ]
    for code, name in chosen.items():
        quoted = name.replace("\\", "\\\\").replace('"', '\\"')
        lines.append(f'    ("{code}", "{quoted}"),')
    return "\n".join([*lines, "];", ""])


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    folder = Path(sys.argv[1])
    package = json.loads((folder / "package.json").read_text(encoding="utf-8"))
    if package["name"] != "cldr-localenames-full":
        sys.exit(f"{folder} is {package['name']} and not cldr-localenames-full")
    if len(set(ASSIGNED)) != 249:
        sys.exit("ISO 3166-1 has 249 codes. If that has changed, change it here and in src/tests.rs.")
    files = {
        file: source(package["version"], language, names(folder, language))
        for file, language in LANGUAGES.items()
    }
    out = Path(__file__).resolve().parent.parent / "src" / "names"
    for file, text in files.items():
        (out / f"{file}.rs").write_text(text, encoding="utf-8")
    print(f"{len(files)} files from cldr-localenames-full {package['version']}")


if __name__ == "__main__":
    main()
