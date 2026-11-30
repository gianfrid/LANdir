// Tests for security.dart against golden vectors exported from landir.py.

import 'dart:convert';
import 'dart:io';

import 'package:landir_app/src/core/security.dart';
import 'package:test/test.dart';

late String tmpDir;

List<dynamic> loadFixture(String name) {
  final file = File('test/fixtures/$name');
  return jsonDecode(file.readAsStringSync()) as List<dynamic>;
}

void main() {
  setUpAll(() {
    tmpDir = Directory.systemTemp.createTempSync('landir_test_').path;
  });

  tearDownAll(() {
    Directory(tmpDir).deleteSync(recursive: true);
  });

  group('safeName golden vectors', () {
    final vectors = loadFixture('safe_name.json');
    for (final v in vectors) {
      final input = v['input'] as String;
      test('safeName(${jsonEncode(input)})', () {
        final kind = v['kind'] as String;
        if (kind == 'exact') {
          expect(safeName(input, tmpDir), v['output']);
        } else if (kind == 'pattern') {
          final pattern = RegExp(v['pattern'] as String);
          expect(pattern.hasMatch(safeName(input, tmpDir)), isTrue,
              reason: 'expected pattern ${v['pattern']} for input $input');
        } else if (kind == 'error') {
          expect(() => safeName(input, tmpDir), throwsArgumentError);
        }
      });
    }

    test('collision adds timestamp suffix (pattern)', () {
      final fixture =
          jsonDecode(File('test/fixtures/safe_name_collision.json').readAsStringSync())
              as Map<String, dynamic>;
      final input = fixture['input'] as String;
      // Create the file so a collision occurs
      File('$tmpDir/$input').writeAsStringSync('existing');
      final result = safeName(input, tmpDir);
      final pattern = RegExp(fixture['pattern'] as String);
      expect(pattern.hasMatch(result), isTrue);
      File('$tmpDir/$input').deleteSync();
    });

    test('numberedName preserves the extension before the counter', () {
      expect(numberedName('myphoto.jpg', 1), 'myphoto (1).jpg');
      expect(numberedName('myphoto.jpg', 12), 'myphoto (12).jpg');
      expect(numberedName('archive.tar.gz', 2), 'archive.tar (2).gz');
      expect(numberedName('noext', 1), 'noext (1)');
    });

    test('Win32 reserved device names and trailing dots fall back to file_',
        () {
      for (final raw in ['CON', 'con.txt', 'AuX', 'nul.md', 'COM1', 'LPT9',
        'foo.', 'trailing.dot.']) {
        expect(RegExp(r'^file_\d{8}_\d{6}_\d{6}$').hasMatch(safeName(raw, tmpDir)),
            isTrue,
            reason: 'expected generated name for $raw');
      }
    });

    test('Win32 lookalikes stay valid', () {
      for (final raw in ['console.txt', 'COM10', 'cone.md', 'auxiliary.txt']) {
        expect(safeName(raw, tmpDir), raw, reason: 'input $raw');
      }
    });

    test('names capped at 255 chars (per-component FS limit)', () {
      expect(safeName('a' * 255, tmpDir), 'a' * 255);
      expect(safeName('a' * 300, tmpDir), 'a' * 255);
      expect(safePathComponent('b' * 300), 'b' * 255);
    });
  });

  group('downloadLookup golden vectors', () {
    setUp(() {
      // Recreate the same layout the export script used
      Directory('$tmpDir/folder/sub').createSync(recursive: true);
      for (final rel in [
        'normal.txt',
        'folder/file.txt',
        'folder/sub/file.txt',
        'with space.txt',
        'semi;colon.txt',
        'unicode_é.txt',
      ]) {
        File('$tmpDir/$rel').writeAsStringSync('content of $rel');
      }
      File('$tmpDir/.hidden').writeAsStringSync('secret');
    });

    final vectors = loadFixture('download_lookup.json');
    for (final v in vectors) {
      final input = v['input'] as String;
      test('downloadLookup(${jsonEncode(input)})', () {
        final result = downloadLookup(input, tmpDir);
        if (v['found'] == true) {
          expect(result, isNotNull);
          expect(result!.endsWith(v['rel'] as String), isTrue,
              reason: 'expected $result to end with ${v['rel']}');
        } else {
          expect(result, isNull);
        }
      });
    }
  });

  group('Windows path normalization (windows-6)', () {
    test('verbatim prefixes and separators are normalized', () {
      expect(normPathForCompare(r'\\?\C:\uploads\f.txt', windows: true),
          'c:/uploads/f.txt');
      expect(normPathForCompare(r'C:\uploads/f.txt', windows: true),
          'c:/uploads/f.txt');
      expect(normPathForCompare(r'\\.\C:\x', windows: true), 'c:/x');
    });

    test('containment works across verbatim-prefix mismatch', () {
      // canonicalize returns \\?\-prefixed paths on one side only
      final root = r'\\?\C:\uploads';
      final rootN = normPathForCompare(root, windows: true);
      bool inside(String p) {
        try {
          return commonPathForCompare(p, root, windows: true) == rootN;
        } catch (_) {
          return false; // no common prefix = not inside
        }
      }
      expect(inside(r'C:\uploads\f.txt'), isTrue);
      expect(inside(r'\\?\C:\uploads\f.txt'), isTrue);
      expect(inside(r'\\?\C:\etc\passwd'), isFalse);
      expect(inside(r'\\?\D:\uploads'), isFalse);
      expect(inside(r'C:\uploads2\x'), isFalse);
    });

    test('non-Windows paths pass through unchanged', () {
      expect(normPathForCompare('/a/b\\c', windows: false), '/a/b\\c');
      expect(normPathForCompare(r'\\?\C:\x', windows: false), r'\\?\C:\x');
    });
  });

  group('symlinked upload root (macOS /var -> /private/var)', () {
    test('nested not-yet-created paths still count as inside', () {
      // macOS temp dirs live under /var, a symlink to /private/var: a
      // non-existent nested path must canonicalize under the RESOLVED root,
      // not keep the symlinked prefix (Python os.path.realpath semantics).
      final real = Directory.systemTemp.createTempSync('landir_real_');
      addTearDown(() => real.deleteSync(recursive: true));
      final link = Link('${real.path}_link')..createSync(real.path);
      addTearDown(() => link.deleteSync());
      final uploadDir = '${link.path}/uploads';
      Directory(uploadDir).createSync(); // exists through the symlink

      expect(insideUploads('$uploadDir/sub/photo.jpg', uploadDir), isTrue);
      expect(sanitizeUploadPath('sub/photo.jpg', uploadDir), 'sub/photo.jpg');
      expect(sanitizeUploadPath('../evil.txt', uploadDir), isNull);
    });
  });
}
