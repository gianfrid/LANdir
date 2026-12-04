# LANdir

[![CI](https://github.com/gianfrid/LANdir/actions/workflows/ci.yml/badge.svg)](https://github.com/gianfrid/LANdir/actions/workflows/ci.yml)
[![macOS (weekly)](https://github.com/gianfrid/LANdir/actions/workflows/macos.yml/badge.svg)](https://github.com/gianfrid/LANdir/actions/workflows/macos.yml)
[![Rolling](https://github.com/gianfrid/LANdir/actions/workflows/rolling.yml/badge.svg)](https://github.com/gianfrid/LANdir/actions/workflows/rolling.yml)

LANdir turns any device into a shared network directory. One device hosts a
small HTTP server; every other device on the same network can then drop files
onto it — from a plain web browser, no app install required — and download
them again. Files land in a local directory (on phones, in the native Files
app).

There is no install step and no config file: a CLI host is a single
stdlib-only Python file (3.7+) or a static Rust binary.

> **Warning: LAN-only tool.** Secret mode is on by default (random token URL); pass `--insecure` only on a trusted LAN. Uploads are unlimited by default (`--max-upload BYTES` caps them). Never expose it to the internet — bind it to your local network only.

## Scope

**Goal:** a universal shared directory for the local network. Any device that
can run a LANdir host becomes a drop point; any device with a web browser can
use it.

- **A web browser is enough.** Uploading and downloading work from any browser
  on the network. The app is an optional, richer client — QR scanning, saved
  servers, file browsing — and the only one that can reach an encrypted host.
- **Hosts run everywhere:** a bare `python3`, the Rust binary or its distroless
  container, or a phone/desktop via the app. New hosts are added by porting the
  same behavior, not by redefining the project.

## Quick start

Nothing to install — fetch and run the Python host (Linux, macOS, Windows;
uploads land in `./uploads` of the directory you start it from):

```bash
# no options: scan the printed QR code from any device on the same network
curl -fsSL https://raw.githubusercontent.com/gianfrid/LANdir/slop/landir.py | python3 -
```

Arguments after `--` are passed to `landir.py`, and `python3 landir.py` from a
clone takes the same flags:

```bash
python3 landir.py [--port PORT] [--dir UPLOADS_DIR] [--insecure | --encrypt]
# defaults: port 8000, uploads in ./uploads, secret mode ON
```

That `curl` pipes whatever the URL returns into `python3`, so only do it with a
source you trust.

The app ships for phones and desktops: every `v*` tag publishes a signed APK,
AppImage, Windows zip and macOS dmg, and a rolling channel tracks every push —
see [RELEASES.md](RELEASES.md).

## Running in a container

The image is the Rust host as a distroless static binary (~4.5 MB, runs as UID
65532); podman and docker both work:

```bash
podman pull ghcr.io/gianfrid/landir:latest
podman run --rm -it -p 8000:8000 -v ./uploads:/app/uploads ghcr.io/gianfrid/landir:latest
# open http://<host-ip>:8000/   (-it gives the full-screen QR code and event log)
```

Mapping a different host port (`-p 18080:8000`) needs `--url`, otherwise the
printed URL and QR code advertise the container's internal port. Building the
image yourself, the reverse-proxy setup and the tag policy:
[BUILD.md](BUILD.md), [RELEASES.md](RELEASES.md).

## Modes

- **Secret (default).** The page and upload endpoint live under a fresh random
  token path (`/<token>/`, `/<token>/upload`) and every other path returns 404;
  the QR code encodes the full secret URL. `--insecure` (`-i`) serves plain
  `/`, `/upload`, ... paths instead — trusted LAN only.
- **Encrypted (`--encrypt`).** No token: the host's key is advertised in the QR
  fragment and only sealed endpoints answer, so **a LANdir app client is
  required** — every plaintext route, the page included, is a blind 404, and a
  browser cannot do it (encryption is impossible in a browser over plain HTTP).
  Mutually exclusive with `--insecure`. The app has the same mode as a toggle
  (default on); the CLI hosts default it off so the browser flow works out of
  the box.
- **Size limit.** Uploads are unlimited by default; `--max-upload BYTES`
  rejects anything larger with 413 before the body is read.

How it works (the wire protocol, where the host key is persisted, the console
UI, the security rules behind all of it) is in [ARCHITECTURE.md](ARCHITECTURE.md),
[SPEC.md](SPEC.md) and the ADRs under [docs/adr](docs/adr).

## See Also

- [RELEASES.md](RELEASES.md) — rolling builds, v* release artifacts, signing
- [BUILD.md](BUILD.md) — building from source, container details, CI
- [CHANGELOG.md](CHANGELOG.md) — what shipped, per release
- [ARCHITECTURE.md](ARCHITECTURE.md) — repo layout, endpoints, per-host internals
- [SPEC.md](SPEC.md) — security rules, testing, conventions
- [GLOSSARY.md](GLOSSARY.md) — project terminology

## License

[AGPL-3.0-or-later](LICENSE)
