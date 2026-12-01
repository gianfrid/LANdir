// Widget test: the host view's QR code scales with the window (qr-scale-1)
// — the 220 floor keeps phones and small windows exactly as before, wide
// desktop windows grow the QR with the pane, and a cap keeps the URL and
// the action buttons below visible (the running view does not scroll).

import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:landir_app/main.dart';
import 'package:landir_app/src/providers/server_provider.dart';
import 'package:qr_flutter/qr_flutter.dart';
import 'package:shared_preferences/shared_preferences.dart';

void main() {
  setUp(() {
    SharedPreferences.setMockInitialValues({});
  });

  /// Pump the app at the given logical window size (dpi 1), switch to the
  /// Host role, and return the rendered QR size.
  Future<double> qrSizeAtWindow(WidgetTester tester, Size window) async {
    tester.view.physicalSize = window;
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.reset);

    final container = ProviderContainer(
      overrides: [serverControllerProvider.overrideWith(_Running.new)],
    );
    addTearDown(container.dispose);
    await tester.pumpWidget(UncontrolledProviderScope(
        container: container, child: const LANdirApp()));
    await tester.pump();

    // Both layouts switch to the Host role with a 'Host' label: a bottom
    // tab on phone windows, a segmented button on wide (desktop) ones.
    await tester.tap(find.text('Host'));
    await tester.pump();

    final qr = tester.widget<QrImageView>(find.byType(QrImageView));
    return qr.size!;
  }

  testWidgets('phone window: the QR stays at the 220 floor', (tester) async {
    final size = await qrSizeAtWindow(tester, const Size(400, 800));
    expect(size, 220.0);
  });

  testWidgets('wide desktop window: the QR expands with the pane',
      (tester) async {
    final size = await qrSizeAtWindow(tester, const Size(1400, 900));
    expect(size, greaterThan(300));
    expect(size, lessThanOrEqualTo(480));
  });

  testWidgets('huge window: the QR is capped at 480', (tester) async {
    final size = await qrSizeAtWindow(tester, const Size(2400, 1600));
    expect(size, 480.0);
  });
}

/// A controller that reports a running server without binding anything.
class _Running extends ServerController {
  static const url = 'http://192.168.1.50:4242/tok/';

  @override
  ServerState build() => const ServerState(
        running: true,
        port: 4242,
        url: url,
        token: 'tok',
      );
}
