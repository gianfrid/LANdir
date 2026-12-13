# Changelog

Notable, user-facing changes per release. The open-work backlog lives in
[TODO.md](TODO.md); this file records what actually shipped.

## 0.1.3 — 2026-12-13

Downloads are one tap away while you browse: the file browser's app bar
now has a Downloads button, so the files this device has saved are
reachable mid-browse instead of after backing out to the main tabs.

The rest is dependency hygiene. On the Rust host, `sha2` 0.11.2 was
**yanked** upstream (now 0.11.3 — `cargo audit` no longer reports it) and
the OS entropy crate moved to `getrandom` 0.4, with the current
`rust:1.100-alpine` build image; the app moves to `file_picker` 13.6.1.
No wire-protocol, endpoint or CLI changes, and `landir.py` is unchanged
since 0.1.0.

Building the Rust host from source now needs **Rust 1.85**, declared as
`rust-version` in `Cargo.toml` (getrandom 0.4 is edition 2024), so an
older toolchain fails with a clear message instead of a compile error.
The published artifacts are unaffected: CI and the `Containerfile` pin
their own toolchains.

Download links for this release:

- **`landir.py`** — the single-file Python host, no dependencies:
  [raw file](https://github.com/gianfrid/LANdir/raw/v0.1.3/landir.py)
  (`python3 landir.py`, see the
  [README](https://github.com/gianfrid/LANdir/blob/v0.1.3/README.md)).
- **Signed APK** (Android, arm64) — attached below; carries the
  Downloads button in the file browser.
- **AppImage** (Linux x64) — attached below; `chmod +x` and run.
- **Container image** (amd64 + arm64, distroless, ~4.5 MB):
  `docker pull ghcr.io/gianfrid/landir:0.1.3` (or `:0.1`; `:latest` /
  `:rolling` track every push instead of releases).
- **Windows zip** (x64) — attached below, **unsigned**: SmartScreen
  will warn on first run; choose "Run anyway". A code-signing
  certificate is not configured yet.
- **macOS dmg** (Apple Silicon, arm64) — attached below, **ad-hoc
  signed**: Gatekeeper shows a notice on first open — right-click the
  app and choose "Open". Configuring the Apple Developer secrets (see
  the macOS dmg signing section in RELEASES.md) and re-running the workflow on
  the tag replaces it with a signed, notarized dmg.

All artifacts are also built from the same tag: `git checkout v0.1.3`
reproduces the sources.

## 0.1.2 — 2026-12-02

New look: the LAN-deer is redrawn — the antlers are now stacks of folders
and documents, warm on one side and cool on the other, on a cream badge —
and regenerated for every host (Android, including a reworked adaptive
icon, iOS, macOS, Linux, Windows). No server behavior changes; `landir.py`
is unchanged since 0.1.0 and the wire protocol is untouched.

Download links for this release:

- **`landir.py`** — the single-file Python host, no dependencies:
  [raw file](https://github.com/gianfrid/LANdir/raw/v0.1.2/landir.py)
  (`python3 landir.py`, see the
  [README](https://github.com/gianfrid/LANdir/blob/v0.1.2/README.md)).
- **Signed APK** (Android, arm64) — attached below; carries the new
  launcher icon.
- **AppImage** (Linux x64) — attached below; `chmod +x` and run.
- **Container image** (amd64 + arm64, distroless, ~4.5 MB):
  `docker pull ghcr.io/gianfrid/landir:0.1.2` (or `:0.1`; `:latest` /
  `:rolling` track every push instead of releases).
- **Windows zip** (x64) — attached below, **unsigned**: SmartScreen
  will warn on first run; choose "Run anyway". A code-signing
  certificate is not configured yet.
- **macOS dmg** (Apple Silicon, arm64) — attached below, **ad-hoc
  signed**: Gatekeeper shows a notice on first open — right-click the
  app and choose "Open". Configuring the Apple Developer secrets (see
  the macOS dmg signing section in RELEASES.md) and re-running the workflow on
  the tag replaces it with a signed, notarized dmg.

All artifacts are also built from the same tag: `git checkout v0.1.2`
reproduces the sources.

## 0.1.1 — 2026-12-02

Maintenance release: the app's host view scales its QR code with the
window (bigger window, bigger scannable code), and the release pipeline
now verifies its own published artifacts after every tag — asset
completeness, APK signer identity, multi-arch image manifest. No
server behavior changes; `landir.py` is unchanged since 0.1.0.

Download links for this release:

- **`landir.py`** — the single-file Python host, no dependencies:
  [raw file](https://github.com/gianfrid/LANdir/raw/v0.1.1/landir.py)
  (`python3 landir.py`, see the
  [README](https://github.com/gianfrid/LANdir/blob/v0.1.1/README.md)).
- **Signed APK** (Android, arm64) — attached below; carries the QR
  scaling fix. Same caveats as 0.1.0 for the other artifacts: the
  **AppImage** (Linux x64), **Windows zip** (unsigned — SmartScreen
  warns) and **macOS dmg** (ad-hoc signed — Gatekeeper notice) are
  attached below.
- **Container image** (amd64 + arm64, distroless, ~4.5 MB):
  `docker pull ghcr.io/gianfrid/landir:0.1.1` (or `:0.1`, which now
  tracks this release).

All artifacts are also built from the same tag: `git checkout v0.1.1`
reproduces the sources.

## 0.1.0 — 2026-12-01

First release. LANdir turns any device into a shared network directory:
one device hosts a small HTTP server, every other device on the same
network can drop files onto it from a plain browser and download them
again. Hosts: `landir.py` (a bare `python3`, stdlib only), a Rust
binary / distroless container image, and the Flutter app (Android,
iOS, Linux, macOS, Windows). Secret mode is on by default; encrypted
mode (`--encrypt` on the CLI hosts, a toggle in the app) seals every
endpoint behind an X25519/ChaCha20-Poly1305 handshake carried in the QR
code.

Download links for this release:

- **`landir.py`** — the single-file Python host, no dependencies:
  [raw file](https://github.com/gianfrid/LANdir/raw/v0.1.0/landir.py)
  (`python3 landir.py`, see the
  [README](https://github.com/gianfrid/LANdir/blob/v0.1.0/README.md)).
- **Signed APK** (Android, arm64) — attached below. The Flutter client:
  QR scanning, saved servers, file browsing.
- **AppImage** (Linux x64) — attached below; `chmod +x` and run.
- **Container image** (amd64 + arm64, distroless, ~4.5 MB):
  `docker pull ghcr.io/gianfrid/landir:0.1.0` (or `:0.1`; `:latest` /
  `:rolling` track every push instead of releases).
- **Windows zip** (x64) — attached below, **unsigned**: SmartScreen
  will warn on first run; choose "Run anyway". A code-signing
  certificate is not configured yet.
- **macOS dmg** (Apple Silicon, arm64) — attached below, **ad-hoc
  signed**: Gatekeeper shows a notice on first open — right-click the
  app and choose "Open". Configuring the Apple Developer secrets (see
  the macOS dmg signing section in RELEASES.md) and re-running the workflow on
  the tag replaces it with a signed, notarized dmg.

All artifacts are also built from the same tag: `git checkout v0.1.0`
reproduces the sources.
