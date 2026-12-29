#!/usr/bin/env python3
"""Extract a version section from the plugin changelog."""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CHANGELOG = ROOT / "plugins/hexeditor/CHANGELOG.md"


def fail(message: str) -> None:
    print(f"error: {message}", file=sys.stderr)
    raise SystemExit(1)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("version")
    parser.add_argument("--changelog", type=Path, default=CHANGELOG)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()

    text = args.changelog.read_text(encoding="utf-8")
    heading = re.compile(r"^##\s+" + re.escape(args.version) + r"\s*$", re.M)
    match = heading.search(text)
    if not match:
        fail(f"no section for {args.version} in {args.changelog}")
    rest = text[match.end() :]
    next_heading = re.search(r"^##\s+", rest, re.M)
    body = (rest[: next_heading.start()] if next_heading else rest).strip()
    if not body:
        fail(f"empty section for {args.version} in {args.changelog}")
    if args.output:
        args.output.write_text(body + "\n", encoding="utf-8")
    else:
        sys.stdout.write(body + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
