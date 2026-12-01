# LANdir

[![CI](https://github.com/gianfrid/LANdir/actions/workflows/ci.yml/badge.svg)](https://github.com/gianfrid/LANdir/actions/workflows/ci.yml)
[![macOS (weekly)](https://github.com/gianfrid/LANdir/actions/workflows/macos.yml/badge.svg)](https://github.com/gianfrid/LANdir/actions/workflows/macos.yml)
[![Rolling](https://github.com/gianfrid/LANdir/actions/workflows/rolling.yml/badge.svg)](https://github.com/gianfrid/LANdir/actions/workflows/rolling.yml)

LANdir turns any device into a shared network directory. One device hosts a
small HTTP server; every other device on the same network can then drop files
onto it — from a plain web browser, no app install required — and download
them again. Files land in a local directory (on phones, in the native Files
app).

> **Warning: LAN-only tool.** Secret mode is on by default (random token URL); pass `--insecure` only on a trusted LAN. There is no upload size limit by default (pass `--max-upload BYTES` to reject larger uploads with 413). Never expose it to the internet — bind it to your local network only.

**Downloads:** every `v*` tag publishes a signed APK, AppImage, Windows zip,
macOS dmg, and a multi-arch container image; a rolling channel tracks every
push — see [RELEASES.md](RELEASES.md).

## Scope

**Goal:** a universal shared directory for the local network. Any device that
can run a LANdir host becomes a drop point; any device with a web browser can
use it.

- **Client requirement is minimal: a web browser.** Uploading and downloading
  work from any browser on the network. The Flutter app is an optional,
  richer client (QR scanning, saved servers, file browsing) for when a plain
  browser is not enough — a custom client, not a requirement.
- **Hosts run everywhere:** a bare `python3` (`landir.py`), a Rust binary or
  distroless container (`src/`), or a phone/desktop via the Flutter app
  (`app/`). The set of supported devices and runtimes is expected to grow;
  new hosts are added by porting the same behavior, not by redefining the
  project.
- **Interoperability, not identical flags.** The Python, Rust, and Dart
  hosts must interoperate — same endpoints and security rules, so any
  browser or app client works against any host. Identical CLI flags are a
  means to that end, not the objective. `landir.py` is the reference: a
  behavior change lands there first (with tests), then is ported.

## Layout

- `landir.py` — single-file, zero-dependency Python application (server, HTML page, upload handling, QR code encoder/renderer, pure-stdlib sealed-mode crypto). Reference implementation; must run on a bare python3.
- `src/` + `Cargo.toml` — Rust implementation (axum/tokio). Same CLI and endpoints; distributed as a container image, so crates are fine here.
- `app/` — Flutter app (Android, iOS, Linux, macOS desktop). Hosts the drop server on the phone and acts as a client to any LANdir server. Pure-Dart core in `app/lib/src/core/` is tested against golden vectors from `landir.py`. See [ARCHITECTURE.md](ARCHITECTURE.md) and [ADR 0001](docs/adr/0001-flutter-multiplatform.md).
- `tests/test_landir.py` — stdlib-unittest suite for the Python version (no dependencies).
- `uploads/` — default upload target, created on start. Runtime data, do not commit.

## Running

```bash
python3 landir.py [--port PORT] [--dir UPLOADS_DIR] [--insecure | --encrypt]
# defaults: port 8000, uploads in ./uploads, secret mode ON
```

Both CLI hosts run on Linux, macOS, and Windows; CI runs each test suite
plus an end-to-end socket smoke of both hosts on every push (details in
[BUILD.md](BUILD.md)). (The container image below is
Linux-only. On Windows there is no stdlib `curses`, so the server runs in
plain log mode; the QR/stdout output is forced to UTF-8 there.)

Or run it straight from GitHub, no clone needed — arguments after `--` are passed to `landir.py` (uploads land in `./uploads` of your current directory):

```bash
# simple sharing: no options, defaults are fine (port 8000, secret mode ON —
# scan the printed QR code from any device on the same network)
curl -fsSL https://raw.githubusercontent.com/gianfrid/LANdir/slop/landir.py | python3 -

# advanced: encrypted mode — only a LANdir app client can connect (scan the QR
# with the app); browsers get 404, since encryption is not possible in a
# browser over plain HTTP
curl -fsSL https://raw.githubusercontent.com/gianfrid/LANdir/slop/landir.py | python3 - --encrypt
```

Note this pipes whatever the URL returns into `python3`, so only do it with a source you trust.

At startup the server prints the URL to open, rendered as a scannable QR code (ANSI half-blocks). If the requested port is occupied — or `--port 0` is given, which delegates the choice — the server automatically falls back to a random available high port (32768-60999), except in the container image with `--url` set (see below).

On an interactive terminal the server shows a full-screen view instead: the QR code and the list of currently-online client IPs stay visible on top (`q` toggles the QR panel), and a scrollable event log below shows who uploaded or downloaded what (arrows/PgUp/PgDn scroll). File-listing polls are never logged as lines — they only keep a client visible in the online list for 10 s after its last request. When output is not a TTY it falls back to plain log lines with the same filtering. This applies to both implementations: `landir.py` uses curses (Unix only — elsewhere it falls back to plain logs), and the Rust binary uses ratatui/crossterm, so it also shows the full-screen UI when the container is run with a TTY (`podman run -it ...`) and plain logs when it is not (e.g. `podman logs`).

Secret mode is the default: the page and upload endpoint live under a fresh random token path (`/<token>/`, `/<token>/upload`) and every other path returns 404; the QR code encodes the full secret URL. Pass `--insecure` (`-i`) to serve on plain `/`, `/upload`, ... URLs instead.

Uploads are unlimited by default (dropping big files is the point). The whole request body is buffered in memory before parsing, so if you run `--insecure` on a shared/hostile LAN — or simply want a bound on per-request memory — pass `--max-upload BYTES`: both CLI implementations then reject any larger upload with `413` **before reading its body** (plaintext mode: on the `Content-Length` header; encrypted mode: on the wire size of the sealed envelope, which is exactly its plaintext plus 61 bytes). It does not bound total disk usage — an authorized uploader can still fill the disk with many small files.

**Encrypted mode** (`--encrypt`, both CLI implementations; mutually exclusive with `--insecure`): instead of a token, the host generates a long-term X25519 host key (persisted outside the uploads dir — `$LANDIR_KEY_DIR`, else `$XDG_CONFIG_HOME/landir`, else the platform default (`~/Library/Application Support/landir` on macOS, `%APPDATA%\landir` on Windows, `~/.config/landir` under `$HOME` elsewhere), else a `.landir/` dir next to the uploads dir) and advertises it in the QR fragment: `http://<ip>:<port>/#k=<key>`. Only the sealed endpoints answer then — `POST /supload`, `/sfiles`, `/sls`, `/sfl` — and every plaintext route (page included) is a blind 404, so files are neither readable nor writable without the key. **A LANdir client (the app) is required to access an encrypted host** — scan the QR with the app; the startup output says so explicitly. **Encryption is not possible in a browser over plain HTTP** (nothing in the web platform authenticates first-load JS), so browsers only get 404s from an encrypted host. The wire protocol (X25519 ‖ HKDF-SHA256 ‖ ChaCha20-Poly1305 sealed envelopes) is identical across `landir.py`, the Rust binary, and the app — see [ADR 0003](docs/adr/0003-sealed-app-endpoints.md), [ADR 0004](docs/adr/0004-cli-encrypted-mode.md), and [the design doc](docs/design/001-qr-paired-app-encryption.md). Unlike the app (encryption toggle default on), the CLI hosts default it **off** so the browser flow keeps working out of the box.

Python 3.7+ standard library only. No packaging, no install step, no config files (the only env var is `LANDIR_KEY_DIR`, which picks where the `--encrypt` host key is persisted). Do not introduce dependencies without an explicit request.

## Running in a container

The default `Containerfile` (podman/docker compatible) builds the **Rust**
implementation as a distroless static image (~4.5 MB; static binary ~1.3 MB,
no shell/libc/package manager, runs as UID 65532):

```bash
# pull the prebuilt image (published to the GitHub Container Registry on
# every push to slop — moving tags — and on every v* tag; public, no
# login needed)
podman pull ghcr.io/gianfrid/landir:latest
# docker pull ghcr.io/gianfrid/landir:latest   # also works

# run (-it attaches a TTY so Ctrl+C stops the server; uploads persist to
# ./uploads on the host)
podman run --rm -it -p 8000:8000 -v ./uploads:/app/uploads ghcr.io/gianfrid/landir:latest
# open http://<host-ip>:8000/

# or build the image yourself from the Containerfile — see BUILD.md
```

Image tags in short: `latest` / `rolling` are moving tags rebuilt on every
push (amd64); each `v*` tag publishes a version-pinned multi-arch image
(amd64 + arm64) — the full policy is in [RELEASES.md](RELEASES.md).

### Publishing on a different host port

The container cannot know which host port you mapped, so always pass `--url`
with the origin clients should use. Without it the printed URL and QR code
advertise the port bound *inside* the container, which is unreachable:

```bash
podman run --rm -it -p 18080:8000 -v ./uploads:/app/uploads \
  landir --url http://192.168.1.50:18080
# QR and printed URL now say http://192.168.1.50:18080/<token>/
```

`--url` takes a full origin (`http` or `https`, host, optional port, no path);
the secret token path is still appended. With `--url` set, an occupied listen
port is a fatal error rather than a silent fallback to a random port, since
the mapping is fixed and a fallback would print a URL that cannot work.

#### HTTPS behind a reverse proxy

The server itself only speaks plain HTTP. `--url https://…` is correct only
when a TLS-terminating reverse proxy sits in front of it; without one, clients
scanning the QR get a TLS handshake error (the server cannot answer it).
For example, with Caddy fronting the container:

```bash
# Caddyfile: terminates TLS for clients, proxies plain HTTP to LANdir
#   landir.example.com {
#       reverse_proxy localhost:18080
#   }
podman run --rm -d -p 18080:8000 -v ./uploads:/app/uploads \
  landir --url https://landir.example.com
```

The QR then advertises `https://landir.example.com/<token>/`; clients reach
LANdir through the proxy's TLS. Note the proxy can also see all traffic —
only front it with software you trust on a network you trust.

> `--url` exists only in the Rust implementation (the one the container
> ships). `landir.py` and the Flutter app are not run behind a port mapping.

## Flutter app (Android / iOS / Linux / macOS / Windows)

The `app/` directory is a Flutter project implementing the host server (role #1)
and client (role #2) for Android, iOS, Linux, macOS, and Windows desktop. The security-critical
core (`app/lib/src/core/`) is pure Dart, tested against golden vectors exported
from `landir.py` via `scripts/export_golden.py`. Build and run commands live in
[BUILD.md](BUILD.md).

**App = secure path; browser = documented plaintext.** Every host has an
**encryption mode** — in the app it is a persisted toggle (default on); on
the CLI hosts (`landir.py`, Rust) it is the opt-in `--encrypt` flag
(default off). With the mode on, only a LANdir app client can connect —
every plaintext route answers 404, browsers included — and files are
neither readable nor writable without the key; with the mode off, anyone
with the URL, browsers included, can connect, and Secret URL mode controls
the token path again. The full mechanics and the wire protocol are in the
**Encrypted mode** paragraph under [Running](#running) above and in
[ADR 0004](docs/adr/0004-cli-encrypted-mode.md).

See [GLOSSARY.md](GLOSSARY.md) for terminology.

> **Platform caveats:** on iOS the server runs only while the app is in the foreground (Apple suspends backgrounded apps — shown as an in-app warning). On Android a foreground service keeps it alive, but some OEMs (MIUI et al.) may still kill it. AP client isolation on some Wi-Fi networks blocks phone↔phone traffic regardless of app (same LAN caveat as the desktop version). See [ADR 0001](docs/adr/0001-flutter-multiplatform.md).

## See Also

- [RELEASES.md](RELEASES.md) — Distribution channels: rolling builds, v* release artifacts, signing
- [BUILD.md](BUILD.md) — Building from source and CI
- [CHANGELOG.md](CHANGELOG.md) — What shipped, per release
- [ARCHITECTURE.md](ARCHITECTURE.md) — Technical architecture details and design decisions
- [SPEC.md](SPEC.md) — Security rules, testing procedures, and conventions
- [GLOSSARY.md](GLOSSARY.md) — Project terminology

## License

[AGPL-3.0-or-later](LICENSE)
