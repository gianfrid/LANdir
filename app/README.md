# LANdir app

The Flutter app for LANdir — Android, iOS, and Linux/macOS/Windows desktop from
one codebase (why Flutter: [ADR 0001](../docs/adr/0001-flutter-multiplatform.md)).
It implements both roles:

- **Host** — runs the drop server on the device itself. On Android a foreground
  service keeps it alive and files land in `MediaStore` downloads; on iOS they
  land in the app's Documents directory (native Files app); on desktop the host
  view lets you pick the save directory.
- **Client** — scans a host's QR code, remembers servers, browses and downloads
  files from any LANdir host.

A plain web browser is enough to use any LANdir host; the app is the optional
richer client — and the only client that can reach an **encrypted** host.

## Encryption mode

The app has a persisted **encryption mode** toggle, **on by default**. With it
on, the app speaks the sealed protocol (X25519 ‖ HKDF-SHA256 ‖
ChaCha20-Poly1305) and only app clients can connect: the host answers every
plaintext route, the page included, with a blind 404. A browser cannot connect
to such a host — nothing in the web platform authenticates first-load JS over
plain HTTP. The CLI hosts have the same mode as the opt-in `--encrypt` flag
(off by default, so the browser flow works out of the box). Mechanics and wire
protocol: [ADR 0003](../docs/adr/0003-sealed-app-endpoints.md),
[ADR 0004](../docs/adr/0004-cli-encrypted-mode.md),
[design doc](../docs/design/001-qr-paired-app-encryption.md).

## Platform caveats

- **iOS:** the server runs only while the app is in the foreground — Apple
  suspends backgrounded apps (shown as an in-app warning).
- **Android:** a foreground service keeps it alive, but some OEMs (MIUI et al.)
  may still kill it.
- **Wi-Fi client isolation:** AP isolation on some networks blocks phone↔phone
  traffic regardless of the app — the same LAN caveat as the desktop hosts.

## Code and builds

`lib/src/core/` is pure Dart (no Flutter imports) and is tested against golden
vectors exported from `landir.py` by `scripts/export_golden.py`;
`lib/src/views/` and `lib/src/providers/` are the Flutter UI layer. Build, run
and test commands are in [../BUILD.md](../BUILD.md), internals in
[../ARCHITECTURE.md](../ARCHITECTURE.md).
