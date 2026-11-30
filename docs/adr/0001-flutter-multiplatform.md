# Flutter multiplatform app for Android, iOS, and Linux desktop

The mobile/desktop client and host app lives in `app/` as a single Flutter/Dart
codebase, rather than native Kotlin or per-platform code. Flutter was chosen
because one codebase ships Android, iOS, and a Linux desktop admin view —
the project goal is multiplatform release, and maintaining three native
codebases was not viable. The alternative (native Kotlin + separate iOS app)
was considered and rejected: it would triple the implementation cost for the
same feature set.

Consequences that are deliberate, not accidental:

- **iOS runs the server foreground-only.** Apple suspends backgrounded apps;
  there is no reliable way to keep the HTTP server alive in the background.
  This is documented and surfaced as an in-app warning. Android uses a
  foreground service (`flutter_foreground_task`) and survives screen-off.
- **Storage goes through a `FileSink` interface** (`MediaStore.Downloads` on
  Android via platform channel, app Documents directory on iOS with
  `UIFileSharingEnabled`). Received files are always visible in the native
  Files app on both platforms.
- **Hotspot hosting:** on Android API 30+ the app requests
  `LocalOnlyHotspot` (no location permission needed); on iOS the user enables
  Personal Hotspot manually. The phone's hotspot/LAN IP is auto-detected via
  `NetworkInterface.list()` and encoded in the QR code.
- **Dependency policy:** only well-known, audited pub.dev packages, each added
  when its milestone needs it (`qr_flutter`, `flutter_foreground_task`,
  `path_provider`, `mobile_scanner`, `file_picker`, `shared_preferences`,
  `flutter_launcher_icons`). The zero-dependency rule applies to `landir.py`
  only, not to the Flutter app.
- **Security parity is enforced by golden vectors:** `scripts/export_golden.py`
  exports adversarial fixtures from `landir.py`; the pure-Dart core
  (`app/lib/src/core/`, no Flutter imports) is tested byte-identical against
  them with `dart test`.
- **License:** AGPL-3.0-or-later, same as the rest of the repo.
  minSdk 26, iOS 15+.

Status: accepted

Amendment (2026-11-29): a macOS desktop target (`app/macos/`) was added.
No Dart changes were needed — every platform branch treats non-Android/iOS
as "desktop" (dart:io sinks, path_provider, file_picker), so macOS rides
the existing desktop path; the Android-only channels (MediaStore, hotspot,
SAF, share-intent) are never invoked there. CI runs the app's analyze/test
plus a debug `flutter build macos` on macos-latest. See
[docs/plans/2026-11-29-macos-5.md](../plans/2026-11-29-macos-5.md).

Amendment (2026-11-30): a Windows desktop target (`app/windows/`) was added,
same shape as the macOS one — no Dart changes needed, the desktop branches
ride as-is. CI runs the app's analyze/test plus a debug
`flutter build windows` on windows-latest. See
[docs/plans/2026-11-30-windows-8.md](../plans/2026-11-30-windows-8.md).
