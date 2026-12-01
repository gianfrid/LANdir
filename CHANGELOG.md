# Changelog

Notable, user-facing changes per release. The open-work backlog lives in
[TODO.md](TODO.md); this file records what actually shipped.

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
