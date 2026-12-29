from __future__ import annotations

import hashlib
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parent
BINARIES = SCRIPTS / "binaries.py"
CHANGELOG = SCRIPTS / "changelog.py"
TARGETS = [
    "macos-arm64",
    "macos-x64",
    "linux-arm64",
    "linux-x64",
    "windows-arm64",
    "windows-x64",
]


def run(script: Path, *args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [sys.executable, str(script), *args],
        capture_output=True,
        text=True,
    )


class BinariesTests(unittest.TestCase):
    def setUp(self) -> None:
        self.dir = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.dist = self.dir / "dist"
        self.dist.mkdir()
        for target in TARGETS:
            (self.dist / f"winc-hexeditor-{target}.zip").write_bytes(target.encode())

    def manifest(self, text: str) -> Path:
        path = self.dir / "plugin.json"
        path.write_text(text, encoding="utf-8")
        return path

    def test_records_every_archive(self) -> None:
        manifest = self.manifest(
            '{\n'
            '  "version": "0.2.2",\n'
            '  "main": {\n'
            '    "platforms": ["macos", "linux", "windows"]\n'
            '  }\n'
            '}\n'
        )
        result = run(
            BINARIES,
            "v0.2.2",
            "--dist",
            str(self.dist),
            "--manifest",
            str(manifest),
            "--repo",
            "example/hex",
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        binaries = json.loads(manifest.read_text(encoding="utf-8"))["main"]["binaries"]
        self.assertEqual(set(binaries), set(TARGETS))
        for target in TARGETS:
            data = target.encode()
            entry = binaries[target]
            self.assertEqual(
                entry["url"],
                f"https://github.com/example/hex/releases/download/v0.2.2/winc-hexeditor-{target}.zip",
            )
            self.assertEqual(entry["sha256"], hashlib.sha256(data).hexdigest())
            self.assertEqual(entry["size"], len(data))

    def test_replaces_existing_binaries(self) -> None:
        manifest = self.manifest(
            '{\n'
            '  "version": "0.2.2",\n'
            '  "main": {\n'
            '    "platforms": ["macos", "linux", "windows"],\n'
            '    "binaries": {\n'
            '      "macos-arm64": {\n'
            '        "url": "https://example.invalid/old",\n'
            '        "sha256": "00",\n'
            '        "size": 0\n'
            '      }\n'
            '    }\n'
            '  }\n'
            '}\n'
        )
        result = run(
            BINARIES,
            "v0.2.2",
            "--dist",
            str(self.dist),
            "--manifest",
            str(manifest),
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        text = manifest.read_text(encoding="utf-8")
        self.assertNotIn("example.invalid", text)
        binaries = json.loads(text)["main"]["binaries"]
        self.assertEqual(set(binaries), set(TARGETS))

    def test_rejects_a_tag_that_does_not_match_the_version(self) -> None:
        manifest = self.manifest('{"version": "0.2.2", "main": {"platforms": []}}')
        result = run(
            BINARIES,
            "v0.2.1",
            "--dist",
            str(self.dist),
            "--manifest",
            str(manifest),
        )
        self.assertEqual(result.returncode, 1)
        self.assertIn("does not match manifest version", result.stderr)

    def test_rejects_a_missing_archive(self) -> None:
        (self.dist / "winc-hexeditor-linux-x64.zip").unlink()
        manifest = self.manifest('{"version": "0.2.2", "main": {"platforms": []}}')
        result = run(
            BINARIES,
            "v0.2.2",
            "--dist",
            str(self.dist),
            "--manifest",
            str(manifest),
        )
        self.assertEqual(result.returncode, 1)
        self.assertIn("missing archive", result.stderr)


class ChangelogTests(unittest.TestCase):
    CHANGELOG_TEXT = (
        "# Changelog\n\n"
        "## 0.2.2\n\n"
        "- first fix\n"
        "- second fix\n\n"
        "## 0.2.1\n\n"
        "- older fix\n"
    )

    def setUp(self) -> None:
        self.dir = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.changelog = self.dir / "CHANGELOG.md"
        self.changelog.write_text(self.CHANGELOG_TEXT, encoding="utf-8")

    def test_prints_the_matching_section(self) -> None:
        result = run(CHANGELOG, "0.2.2", "--changelog", str(self.changelog))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, "- first fix\n- second fix\n")

    def test_writes_the_section_to_a_file(self) -> None:
        output = self.dir / "notes.md"
        result = run(
            CHANGELOG,
            "0.2.1",
            "--changelog",
            str(self.changelog),
            "--output",
            str(output),
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(output.read_text(encoding="utf-8"), "- older fix\n")

    def test_rejects_a_missing_version(self) -> None:
        result = run(CHANGELOG, "0.3.0", "--changelog", str(self.changelog))
        self.assertEqual(result.returncode, 1)
        self.assertIn("no section for 0.3.0", result.stderr)

    def test_rejects_an_empty_section(self) -> None:
        self.changelog.write_text(
            "# Changelog\n\n## 0.2.2\n\n## 0.2.1\n\n- older fix\n", encoding="utf-8"
        )
        result = run(CHANGELOG, "0.2.2", "--changelog", str(self.changelog))
        self.assertEqual(result.returncode, 1)
        self.assertIn("empty section for 0.2.2", result.stderr)


if __name__ == "__main__":
    unittest.main()
