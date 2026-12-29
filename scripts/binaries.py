#!/usr/bin/env python3
"""Record the release archives in the plugin manifest."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "plugins/hexeditor/plugin.json"
TARGETS = [
    "macos-arm64",
    "macos-x64",
    "linux-arm64",
    "linux-x64",
    "windows-arm64",
    "windows-x64",
]
DEFAULT_REPO = "cainiao1992/winc-hexeditor"


def fail(message: str) -> None:
    print(f"error: {message}", file=sys.stderr)
    raise SystemExit(1)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tag")
    parser.add_argument("--dist", type=Path, default=ROOT / "dist")
    parser.add_argument("--manifest", type=Path, default=MANIFEST)
    parser.add_argument("--repo", default=os.environ.get("GITHUB_REPOSITORY", DEFAULT_REPO))
    args = parser.parse_args()

    text = args.manifest.read_text(encoding="utf-8")
    version = json.loads(text).get("version")
    if args.tag != f"v{version}":
        fail(f"tag {args.tag!r} does not match manifest version {version!r}")

    blocks = []
    for index, target in enumerate(TARGETS):
        archive = args.dist / f"winc-hexeditor-{target}.zip"
        if not archive.is_file():
            fail(f"missing archive: {archive}")
        data = archive.read_bytes()
        url = f"https://github.com/{args.repo}/releases/download/{args.tag}/{archive.name}"
        comma = "," if index + 1 < len(TARGETS) else ""
        blocks.append(
            f'      "{target}": {{\n'
            f'        "url": "{url}",\n'
            f'        "sha256": "{hashlib.sha256(data).hexdigest()}",\n'
            f'        "size": {len(data)}\n'
            f"      }}{comma}"
        )
    binaries = '    "binaries": {\n' + "\n".join(blocks) + "\n    }"

    existing = re.compile(r'\n    "binaries": \{\n.*?\n    \}', re.S)
    if existing.search(text):
        updated = existing.sub(lambda _: "\n" + binaries, text, count=1)
    else:
        platforms = re.compile(r'(\n    "platforms": \[[^\]]*\])')
        if not platforms.search(text):
            fail("could not find main.platforms in the manifest")
        updated = platforms.sub(lambda match: match.group(1) + ",\n" + binaries, text, count=1)

    parsed = json.loads(updated)
    if set(parsed.get("main", {}).get("binaries", {})) != set(TARGETS):
        fail("the updated manifest does not list every target")

    if updated != text:
        args.manifest.write_text(updated, encoding="utf-8")
        print(f"updated {args.manifest}")
    else:
        print(f"{args.manifest} is up to date")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
