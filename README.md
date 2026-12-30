# Hex Editor for Winc

Edit binary files in Winc, with an offset, hexadecimal and ASCII view.

[English guide](plugins/hexeditor/README.md) · [简体中文](plugins/hexeditor/README.zh-CN.md)

## Install

In Winc 0.4.1 or later, open Settings → Plugins → Add plugin, choose Git, and enter
`https://github.com/cainiao1992/winc-hexeditor`. Enable Hex Editor and approve its executable.

## Development

Requires stable Rust.

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
python3 -m unittest discover -s scripts -p 'test_*.py'
cargo build --release
mkdir -p plugins/hexeditor/.winc-bin
cp target/release/winc-hexeditor plugins/hexeditor/.winc-bin/
```

The manifest requires Winc 0.4.1 or later for ranged reads and writes, canvas editing commands and
`openWithOnly` pages.

## Releasing

Push a `v<version>` tag. GitHub Actions builds the six platform archives, publishes them as a
GitHub release whose notes come from the matching `CHANGELOG.md` section, and records their URLs,
sizes and SHA-256 digests in `plugins/hexeditor/plugin.json`.

## License

MIT.
