// Host view: the main screen of the LANdir app in host role.
// Shows the QR code, URL, and start/stop controls.

import 'dart:io';

import 'package:file_picker/file_picker.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:qr_flutter/qr_flutter.dart';

import '../core/server.dart' show ServerConfig;
import '../providers/server_provider.dart';

class HostView extends ConsumerStatefulWidget {
  const HostView({super.key});

  @override
  ConsumerState<HostView> createState() => _HostViewState();
}

class _HostViewState extends ConsumerState<HostView> {
  @override
  void initState() {
    super.initState();
    // Restore the persisted port and Save directory choices once (mirrors
    // the client view, which loads its registry on creation).
    ref.read(serverControllerProvider.notifier).loadPersistedSettings();
  }

  /// Ask the user where received files should be saved. Null (cancel)
  /// leaves the current choice untouched.
  Future<void> _pickSaveDir() async {
    final path = await FilePicker.getDirectoryPath();
    if (path == null) return;
    ref.read(serverControllerProvider.notifier).setSaveDir(path);
  }

  /// Pick files on this device and write them into the running host's own
  /// sink (lands in Downloads on Android), like a remote upload would.
  Future<void> _pickAndAddFiles(WidgetRef ref) async {
    final files = await FilePicker.pickFiles();
    if (files.isEmpty) return;
    final added = await ref
        .read(serverControllerProvider.notifier)
        .addLocalFiles(files);
    if (!mounted) return;
    final total = files.length;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text(added.allOk
            ? 'Added ${added.ok} file(s)'
            : 'Added ${added.ok} of $total file(s) '
                '(${added.failures.join('; ')})'),
      ),
    );
  }

  /// Pick a folder on this device and write every file in it into the
  /// running host, keeping the folder structure.
  Future<void> _pickAndAddFolder(WidgetRef ref) async {
    final uri = await FilePicker.pickDirectory();
    if (uri == null) return;
    final added =
        await ref.read(serverControllerProvider.notifier).addLocalFolder(uri);
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text(added.allOk
            ? 'Added ${added.ok} file(s) from folder'
            : 'Added ${added.ok} file(s), ${added.failures.length} failed '
                '(${added.failures.join('; ')})'),
      ),
    );
  }

  /// Copy the advertised URL so it can be pasted into a browser on
  /// another device (the QR code is not always scannable).
  Future<void> _copyUrl(String url) async {
    await Clipboard.setData(ClipboardData(text: url));
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      const SnackBar(content: Text('URL copied')),
    );
  }

  @override
  Widget build(BuildContext context) {
    final state = ref.watch(serverControllerProvider);

    return Scaffold(
      appBar: AppBar(title: const Text('LANdir')),
      body: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            if (Platform.isIOS && state.running) ...[
              Card(
                color: Colors.orange.shade100,
                child: const Padding(
                  padding: EdgeInsets.all(12),
                  child: Text(
                    'iOS keeps the server running only while this app is '
                    'in the foreground. Do not leave this screen.',
                    style: TextStyle(color: Colors.black87),
                  ),
                ),
              ),
              const SizedBox(height: 12),
            ],
            if (state.error != null) ...[
              Card(
                color: Colors.red.shade100,
                child: Padding(
                  padding: const EdgeInsets.all(12),
                  child: Text('Error: ${state.error}',
                      style: const TextStyle(color: Colors.black87)),
                ),
              ),
              const SizedBox(height: 12),
            ],
            if (state.warning != null) ...[
              Card(
                color: Colors.orange.shade100,
                child: Padding(
                  padding: const EdgeInsets.all(12),
                  child: Text('Warning: ${state.warning}',
                      style: const TextStyle(color: Colors.black87)),
                ),
              ),
              const SizedBox(height: 12),
            ],
            Expanded(
              child: state.running && state.url != null
                  // The QR scales with the pane (qr-scale-1): 220 is the
                  // floor — phones and small windows render exactly as
                  // before; half the pane's shortest side grows it with
                  // the window; the 480 cap keeps the URL and the action
                  // buttons below visible (the running view does not
                  // scroll).
                  ? LayoutBuilder(
                      builder: (context, constraints) => _runningView(
                        context,
                        ref,
                        state,
                        qrSize: (constraints.biggest.shortestSide * 0.5)
                            .clamp(220.0, 480.0),
                      ),
                    )
                  : _idleView(context, ref, state),
            ),
          ],
        ),
      ),
    );
  }

  Widget _idleView(BuildContext context, WidgetRef ref, ServerState state) {
    return Column(
      mainAxisAlignment: MainAxisAlignment.center,
      children: [
        const Icon(Icons.upload_file, size: 80, color: Colors.grey),
        const SizedBox(height: 16),
        const Text(
          'Start the server to receive files from any device on the network.',
          textAlign: TextAlign.center,
        ),
        const SizedBox(height: 24),
        Row(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            const Text('Port'),
            const SizedBox(width: 12),
            SizedBox(
              width: 100,
              child: _PortField(port: state.requestedPort),
            ),
            const SizedBox(width: 8),
            const Text('0 = random',
                style: TextStyle(color: Colors.grey, fontSize: 12)),
          ],
        ),
        if (canChooseSaveDir) ...[
          const SizedBox(height: 16),
          Row(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              const Text('Save files to'),
              const SizedBox(width: 12),
              Flexible(
                child: Text(
                  state.saveDir ?? 'Documents folder',
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(color: Colors.grey),
                ),
              ),
              IconButton(
                icon: const Icon(Icons.folder_open),
                tooltip: 'Choose folder (long-press to reset)',
                onPressed: _pickSaveDir,
                onLongPress: () => ref
                    .read(serverControllerProvider.notifier)
                    .setSaveDir(null),
              ),
            ],
          ),
        ],
        const SizedBox(height: 16),
        // Secret URL mode is a keyless-host concern: with encryption on,
        // the fixed /s* paths carry the key as the only gate, so there is
        // no token to toggle — hide the switch until encryption is off.
        if (!state.encrypted)
          Row(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              const Text('Secret URL mode'),
              Switch(
                // Keyed so tests can tell the two mode switches apart.
                key: const ValueKey('secret_mode_switch'),
                value: !state.insecure,
                onChanged: (_) =>
                    ref.read(serverControllerProvider.notifier).toggleInsecure(),
              ),
            ],
          ),
        Tooltip(
          message:
              'On: the QR code carries the host key and only the app can '
              'connect via the fixed paths — browsers cannot read or upload '
              'files, no token involved.\n'
              'Off: keyless host — anyone with the URL (browsers included) '
              'connects over plaintext HTTP, and Secret URL mode controls '
              'the token path.',
          child: Wrap(
            alignment: WrapAlignment.center,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              const Text('Encryption'),
              Switch(
                key: const ValueKey('encryption_mode_switch'),
                value: state.encrypted,
                onChanged: (_) => ref
                    .read(serverControllerProvider.notifier)
                    .toggleEncrypted(),
              ),
            ],
          ),
        ),
        const SizedBox(height: 16),
        FilledButton.icon(
          onPressed: () =>
              ref.read(serverControllerProvider.notifier).start(),
          icon: const Icon(Icons.play_arrow),
          label: const Text('Start server'),
        ),
      ],
    );
  }

  Widget _runningView(BuildContext context, WidgetRef ref, ServerState state,
      {required double qrSize}) {
    return Column(
      mainAxisAlignment: MainAxisAlignment.center,
      children: [
        QrImageView(
          data: state.url!,
          version: QrVersions.auto,
          size: qrSize,
          backgroundColor: Colors.white,
        ),
        const SizedBox(height: 16),
        Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Flexible(
              child: SelectableText(
                state.url!,
                textAlign: TextAlign.center,
                style:
                    const TextStyle(fontSize: 16, fontWeight: FontWeight.bold),
              ),
            ),
            IconButton(
              icon: const Icon(Icons.copy),
              tooltip: 'Copy URL',
              onPressed: () => _copyUrl(state.url!),
            ),
          ],
        ),
        if (state.hotspotSsid != null) ...[
          const SizedBox(height: 8),
          Text('Hotspot: ${state.hotspotSsid}',
              style: const TextStyle(color: Colors.grey)),
        ],
        const SizedBox(height: 8),
        Text('Port ${state.port} • ${state.insecure ? 'insecure' : 'secret'} mode',
            style: const TextStyle(color: Colors.grey)),
        const SizedBox(height: 24),
        Row(
          children: [
            Expanded(
              child: FilledButton.icon(
                onPressed: () => _pickAndAddFiles(ref),
                icon: const Icon(Icons.add),
                label: const Text('Add files'),
              ),
            ),
            const SizedBox(width: 12),
            Expanded(
              child: FilledButton.icon(
                onPressed: () => _pickAndAddFolder(ref),
                icon: const Icon(Icons.create_new_folder),
                label: const Text('Add folder'),
              ),
            ),
          ],
        ),
        const SizedBox(height: 12),
        FilledButton.icon(
          onPressed: () =>
              ref.read(serverControllerProvider.notifier).stop(),
          icon: const Icon(Icons.stop),
          label: const Text('Stop server'),
          style: FilledButton.styleFrom(backgroundColor: Colors.red),
        ),
      ],
    );
  }
}

/// Numeric port input for the idle host view. Commits valid drafts
/// (0-65535) to the server controller; an invalid or empty draft is
/// flagged and discarded in favor of the committed port on unfocus, so
/// the field never silently disagrees with the controller.
class _PortField extends ConsumerStatefulWidget {
  const _PortField({required this.port});

  final int port;

  @override
  ConsumerState<_PortField> createState() => _PortFieldState();
}

class _PortFieldState extends ConsumerState<_PortField> {
  late final TextEditingController _controller;
  late final FocusNode _focusNode;
  bool _invalid = false;

  @override
  void initState() {
    super.initState();
    _controller = TextEditingController(text: widget.port.toString());
    _focusNode = FocusNode()..addListener(_onFocusChange);
  }

  void _onFocusChange() {
    if (!_focusNode.hasFocus && _invalid) {
      // Discard the invalid draft; reshow the committed port.
      _controller.text = widget.port.toString();
      setState(() => _invalid = false);
    }
  }

  @override
  void didUpdateWidget(covariant _PortField oldWidget) {
    super.didUpdateWidget(oldWidget);
    // Sync external changes (e.g. reset after stop) without clobbering
    // what the user is currently typing.
    if (int.tryParse(_controller.text) != widget.port) {
      _controller.text = widget.port.toString();
    }
  }

  @override
  void dispose() {
    _focusNode.dispose();
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return TextField(
      controller: _controller,
      focusNode: _focusNode,
      keyboardType: TextInputType.number,
      inputFormatters: [FilteringTextInputFormatter.digitsOnly],
      maxLength: 5,
      decoration: InputDecoration(
        counterText: '',
        isDense: true,
        border: const OutlineInputBorder(),
        errorText: _invalid ? '0 - 65535' : null,
      ),
      onChanged: (value) {
        final port = int.tryParse(value);
        if (port != null && ServerConfig.isValidPort(port)) {
          ref.read(serverControllerProvider.notifier).setPort(port);
          if (_invalid) setState(() => _invalid = false);
        } else {
          setState(() => _invalid = true);
        }
      },
    );
  }
}
