# Architecture

LANdir's goal is a shared network directory usable from any device (see
[README.md](README.md)). It is delivered through interchangeable
host implementations — `landir.py` (Python, the reference), `src/` (Rust,
containerized), and `app/` (Flutter, phone/desktop) — that must interoperate:
same endpoints and security rules (see [SPEC.md](SPEC.md)), so any client
works against any host. `landir.py` is the reference: a behavior change
lands there first (with tests), then is ported. The CLI hosts run on Linux,
macOS, and Windows — CI runs both suites plus an end-to-end smoke of each
host on ubuntu-latest and windows-latest on every push, plus the same
macOS legs in a weekly scheduled workflow (macos.yml) — while the Rust
build is additionally shipped as a Linux container image.

Anyone who can run a host becomes a drop point; any client with a web browser
can use one. The set of supported devices and runtimes is expected to grow:
new hosts are added by porting the same behavior, not by redefining the
project. Identical CLI flags are a means to interoperability, not the
objective.

## Repo layout

- `landir.py` — single-file, zero-dependency Python application (server, HTML
  page, upload handling, QR code encoder/renderer, pure-stdlib sealed-mode
  crypto). Reference implementation; must run on a bare python3.
- `src/` + `Cargo.toml` — Rust implementation (axum/tokio). Same CLI and
  endpoints; distributed as a container image, so crates are fine here.
- `app/` — Flutter app (Android, iOS, Linux, macOS, Windows desktop). Hosts the
  drop server on the phone and acts as a client to any LANdir server; the
  pure-Dart core in `app/lib/src/core/` is tested against golden vectors from
  `landir.py`. See [app/README.md](app/README.md) and
  [ADR 0001](docs/adr/0001-flutter-multiplatform.md).
- `tests/test_landir.py` — stdlib-unittest suite for the Python version (no
  dependencies).
- `uploads/` — default upload target, created on start. Runtime data, do not
  commit.

## Shared endpoint model (all implementations)

- `GET /` serves a fixed HTML string with a drag-and-drop / file-picker UI and
  client-side rendering of the downloads list. In secret mode (default)
  `GET /<token>/` serves the page (bare `/<token>` gets a 302 to add the
  trailing slash) and everything else 404s; with `--insecure` the plain paths
  are served instead.
- `POST /upload` parses `multipart/form-data` manually (boundary split,
  `Content-Disposition` filename extraction) and writes each file to the
  uploads directory / FileSink. In secret mode only `POST /<token>/upload`
  is accepted. The page's JS posts to a relative `upload` path, so it
  resolves correctly under either mode.
- `GET /files` returns a JSON listing (newest first); `GET /fl/<name>`
  streams one file as an attachment; `GET /ls/<path>` lists a subdirectory.
  All move under `/<token>/` in secret mode.
- **Encrypted mode** (app: persisted toggle, default on; CLI hosts:
  `--encrypt`, default off — see
  [ADR 0004](docs/adr/0004-cli-encrypted-mode.md)): no token; the long-term
  X25519 host key rides in the QR fragment (`http://ip:port/#k=<base64url>`);
  only the sealed POST endpoints answer at fixed root paths — `/supload`
  (plaintext = boundary `\r\n` + multipart body), `/sfiles` (empty → sealed
  JSON listing), `/sls` (UTF-8 dir path → sealed listing), `/sfl` (UTF-8 file
  path → sealed file bytes). Request envelope `'L' ‖ ephPub ‖ nonce ‖ ct‖mac`,
  response `'L' ‖ nonce ‖ ct‖mac`; X25519 ‖ HKDF-SHA256 ‖ ChaCha20-Poly1305.
  Every plaintext route (page included) is a blind 404; decrypted bodies flow
  through the same handlers as plaintext (SPEC.md rules unchanged below the
  crypto layer). `landir.py` hand-rolls the crypto in pure stdlib; Rust uses
  `x25519-dalek`/`hkdf`/`sha2`/`chacha20poly1305`; the app uses
  `package:cryptography`. A golden envelope fixture from `landir.py` is
  asserted byte-identical by the Rust suite.

## Runtime behavior (all hosts)

- **Startup output.** The advertised URL is printed and rendered as a
  scannable QR code in ANSI half-blocks; the QR encodes the full secret URL,
  or the `#k=` key fragment in encrypted mode.
- **Port selection.** If the requested port is occupied — or `--port 0` is
  given, which delegates the choice — the server falls back to a random
  available high port (32768-60999). The exception is the container image with
  `--url` set: the port mapping is fixed there, so an occupied port is fatal
  instead of a fallback that would print a URL clients cannot reach (see
  [BUILD.md](BUILD.md)).
- **Console UI.** On an interactive terminal the server shows a full-screen
  view: the QR code and the list of currently-online client IPs stay visible on
  top (`q` toggles the QR panel), with a scrollable event log below
  (arrows/PgUp/PgDn) showing who uploaded or downloaded what. File-listing
  polls are never logged as lines — they only keep a client visible in the
  online list for 10 s after its last request. `landir.py` uses curses (Unix
  only), the Rust binary ratatui/crossterm. Without a TTY both fall back to
  plain log lines with the same filtering, so `podman run -it` gets the
  full-screen view and `podman logs` gets lines.
- **Unverifiable surfaces.** CI cannot exercise interactive consoles: the
  curses TUI on a macOS TTY and the VT/ANSI rendering on a classic Windows
  conhost are the two surfaces no test covers.

## Python — `landir.py`

Single-file, zero-dependency, runs on a bare python3 (3.7+ stdlib only).

- `http.server.ThreadingHTTPServer` with a single `BaseHTTPRequestHandler`
  subclass.
- QR encoder (`qr_matrix` / `qr_terminal` and helpers) is pure stdlib: byte
  mode, EC level M, versions 1-6, Reed-Solomon over GF(256), 8 standard masks
  with penalty selection, ANSI half-block rendering. No QR dependency.
- Sealed-mode crypto (`--encrypt`) is hand-rolled pure stdlib too: X25519
  (RFC 7748 ladder), HKDF-SHA256 (RFC 5869), ChaCha20-Poly1305 (RFC 8439) in
  `src`-level module functions, all verified against the RFC vectors in
  `tests/test_landir.py`.
- CLI args only (argparse). No env vars, no config files (the one exception is
  `LANDIR_KEY_DIR`, which selects where the encrypted-mode host key is
  persisted).

## Rust — `src/` + `Cargo.toml`

Cargo project on axum/tokio, distributed as a distroless container image
(crates pinned in `Cargo.lock`).

- Router in `src/server.rs`, testable in-process via `tower::oneshot` (no
  sockets); the sealed (`--encrypt`) routes live there too, with the crypto
  in `src/crypto.rs` (`x25519-dalek` / `hkdf` / `sha2` / `chacha20poly1305`,
  same wire format as `landir.py` and the app — golden fixture asserted in
  both suites). Path sanitizers in `src/security.rs` / `src/paths.rs`, page
  in `src/page.rs`, listing in `src/listing.rs`, QR in `src/qr.rs`.
- Same flags, endpoints, and security rules as the Python reference.

## Flutter app — `app/`

One Flutter/Dart codebase for Android, iOS, Linux, macOS, and Windows desktop (see
[ADR 0001](docs/adr/0001-flutter-multiplatform.md) for why). Layout:

- **`app/lib/src/core/` — pure Dart, no Flutter imports**, testable on the
  host machine with `flutter test test/core/` (no device needed). HTTP server on `dart:io` `HttpServer`
  directly (no middleware), ports of `safe_name` / `download_lookup`,
  byte-level multipart parser, `FileSink` interface, static HTML page.
  Tested byte-identical against golden vectors exported from `landir.py`
  by `scripts/export_golden.py`.
- **`app/lib/src/views/` + `app/lib/src/providers/` — Flutter UI layer**
  (Riverpod code-gen providers). Host view (QR via `qr_flutter`, start/stop, port selection,
  secret-token toggle, Android foreground service), client view (QR scan via
  `mobile_scanner`, server registry persisted with `shared_preferences`,
  upload via `file_picker`, file browser, download). Responsive layout:
  on wide (desktop) windows a segmented Host/Client toggle with a Downloads
  side panel that auto-hides while the download list is empty (a toolbar
  toggle pins it open); bottom-nav tabs on phone.
- **Platform channels** (`app/lib/src/platform/`): `MediaStoreFileSink`
  writes to `MediaStore.Downloads` on Android (Kotlin in `MainActivity.kt`);
  `DocumentsFileSink` uses the app Documents directory on iOS; on desktop
  the host view lets the user pick the Save directory (a folder chooser via
  `file_picker`, persisted with `shared_preferences` — null means the
  default Documents directory); hotspot via `LocalOnlyHotspot` on Android
  API 30+.

## See Also

- [README.md](README.md) — Project overview and quick start
- [BUILD.md](BUILD.md) — Building from source and CI
- [RELEASES.md](RELEASES.md) — Distribution channels and release artifacts
- [SPEC.md](SPEC.md) — Security rules, testing, and conventions
- [GLOSSARY.md](GLOSSARY.md) — Project terminology
