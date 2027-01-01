"""Writes the licences of the libraries inside a package, which is for the Raspberry Pi
unless another of Rust's targets is named.

    python3 packaging/notices.py [TARGET] > LIBRARIES.txt

It stops if a library brings no licence of its own and packaging/notices/ has none for it.
"""

import json
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
RASPBERRY_PI = "aarch64-unknown-linux-gnu"
LICENCE = re.compile(r"(licen[cs]e|copying|copyright|notice|unlicense)", re.IGNORECASE)

# Libraries that publish no licence text anywhere, only the licence's name.
NAMED_ONLY = {"quad-rand"}

HEADING = """\
This game is free software under the GNU General Public License, version 3 or later: see
LICENSE. Its source is at https://github.com/jo95017/2Dgames

It contains the libraries below, each under its own licence. The source of each is at the
address given and at https://crates.io. The changed copy of miniquad is in the game's own
source, in vendor/miniquad. The Rust standard library, https://github.com/rust-lang/rust, is
under the MIT and Apache 2.0 licences, whose terms appear below.
"""


def linked(metadata):
    """The libraries that end up inside the program, by name."""
    packages = {package["id"]: package for package in metadata["packages"]}
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    root = metadata["resolve"]["root"]
    found, waiting = set(), [root]
    while waiting:
        here = waiting.pop()
        if here in found:
            continue
        found.add(here)
        for needed in nodes[here]["deps"]:
            # The other kinds are only for building and testing.
            if any(kind["kind"] is None for kind in needed["dep_kinds"]):
                waiting.append(needed["pkg"])
    found.remove(root)
    return sorted((packages[one] for one in found), key=lambda p: (p["name"], p["version"]))


def licence_files(package):
    folder = Path(package["manifest_path"]).parent
    own = sorted(f for f in folder.iterdir() if f.is_file() and LICENCE.match(f.name))
    # Ours are named after one library, or after the repository that several share.
    names = [package["name"], (package["repository"] or "").rstrip("/").rpartition("/")[2]]
    ours = [HERE / "notices" / f"{name}.txt" for name in names if name]
    return own or [file for file in ours if file.is_file()][:1]


def main():
    target = sys.argv[1] if len(sys.argv) > 1 else RASPBERRY_PI
    command = ["cargo", "metadata", "--format-version", "1", "--locked"]
    command += ["--filter-platform", target, "--manifest-path", str(HERE.parent / "Cargo.toml")]
    metadata = json.loads(subprocess.run(command, check=True, stdout=subprocess.PIPE).stdout)

    parts, printed, missing = [HEADING], {}, []

    def add(title, files):
        parts.append(f"\n{'=' * 80}\n{title}\n")
        for file in files:
            text = file.read_text(encoding="utf-8", errors="replace").strip()
            words = " ".join(text.split())
            if words in printed:
                parts.append(f"\n[{file.name}: the same words as for {printed[words]}, above]\n")
            else:
                printed[words] = title.splitlines()[0]
                parts.append(f"\n{text}\n")

    for package in linked(metadata):
        name = f"{package['name']} {package['version']}"
        files = licence_files(package)
        if not files and package["name"] not in NAMED_ONLY:
            missing.append(name)
        about = [name, f"Licence: {package['license']}", package["repository"] or ""]
        if not files:
            authors = ", ".join(re.sub(r"\s*<.*?>", "", a) for a in package["authors"])
            about.append(f"By {authors}, who publish no longer notice than this.")
        add("\n".join(line for line in about if line), files)
    add("ProggyClean, the font inside macroquad", [HERE / "notices" / "ProggyClean.txt"])

    if missing:
        sys.exit(f"no licence found for {', '.join(missing)}: add one to packaging/notices/")
    sys.stdout.reconfigure(encoding="utf-8")
    print("".join(parts), end="")


main()
