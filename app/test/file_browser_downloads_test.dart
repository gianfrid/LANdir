// The file browser is a pushed route, so on phones it covers the app's
// bottom-nav tabs. Its Downloads action must still reach the local download
// list in one tap, and popping must return to the browsed directory.

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:landir_app/src/views/downloads_view.dart';
import 'package:landir_app/src/views/file_browser_view.dart';
import 'package:shared_preferences/shared_preferences.dart';

void main() {
  setUp(() {
    SharedPreferences.setMockInitialValues({});
  });

  testWidgets('file browser opens the Downloads list and comes back',
      (tester) async {
    await tester.pumpWidget(
      const ProviderScope(child: MaterialApp(home: FileBrowserView())),
    );
    await tester.pumpAndSettle();

    expect(find.byType(DownloadsView), findsNothing);
    expect(find.byType(FileBrowserView), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('open_downloads')));
    await tester.pumpAndSettle();

    expect(find.byType(DownloadsView), findsOneWidget);
    expect(find.textContaining('Nothing downloaded yet'), findsOneWidget);

    // Back returns to the browser itself (no trip through the main tabs).
    await tester.pageBack();
    await tester.pumpAndSettle();
    expect(find.byType(DownloadsView), findsNothing);
    expect(find.byType(FileBrowserView), findsOneWidget);
  });
}
