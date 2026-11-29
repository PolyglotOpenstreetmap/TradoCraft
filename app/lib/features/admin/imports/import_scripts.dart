import 'dart:convert';
import 'dart:typed_data';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../../app/api.dart';
import '../../../shared/csv_transfer.dart';
import 'imports_api.dart';

final _scriptsProvider = FutureProvider.autoDispose((ref) async {
  final response = await ref
      .watch(dioProvider)
      .get<List<dynamic>>('/api/v1/imports/scripts');
  return response.data!.cast<Map<String, dynamic>>();
});

class ImportScripts extends ConsumerWidget {
  const ImportScripts({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return ref
        .watch(_scriptsProvider)
        .when(
          loading: () => const SizedBox.shrink(),
          error: (_, _) => const Text('Could not load import scripts.'),
          data: (scripts) => Column(
            children: [
              for (final script in scripts)
                _ScriptForm(key: ValueKey(script['id']), script: script),
            ],
          ),
        );
  }
}

class _ScriptForm extends ConsumerStatefulWidget {
  const _ScriptForm({super.key, required this.script});
  final Map<String, dynamic> script;

  @override
  ConsumerState<_ScriptForm> createState() => _ScriptFormState();
}

class _ScriptFormState extends ConsumerState<_ScriptForm> {
  final _files = <String, String>{};
  final _names = <String, String>{};
  final _dates = <String, String>{};
  Map<String, dynamic>? _preview;
  String? _error;
  bool _busy = false;

  Future<void> _perform(Future<void> Function() action) async {
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await action();
    } catch (error) {
      if (mounted) setState(() => _error = 'Import script operation failed.');
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final fields = (widget.script['inputs'] as List)
        .cast<Map<String, dynamic>>();
    final ready = _files.length + _dates.length == fields.length;
    return ExpansionTile(
      title: Text(widget.script['label'] as String),
      children: [
        for (final field in fields)
          if (field['kind'] == 'file')
            ListTile(
              title: Text(field['label'] as String),
              subtitle: Text(_names[field['key']] ?? 'Choose CSV file'),
              enabled: !_busy,
              onTap: () => _perform(() async {
                final picked = await ref.read(csvPickerProvider)();
                if (picked == null || !mounted) return;
                if (picked.bytes.length > 8 * 1024 * 1024) {
                  setState(() => _error = 'Choose a CSV up to 8 MiB.');
                  return;
                }
                final file = await uploadImportFile(
                  ref.read(dioProvider),
                  picked.name,
                  picked.bytes,
                );
                if (!mounted) return;
                setState(() {
                  final key = field['key'] as String;
                  _files[key] = file.id;
                  _names[key] = picked.name;
                  _preview = null;
                });
              }),
            )
          else if (field['kind'] == 'date')
            ListTile(
              title: Text(field['label'] as String),
              subtitle: Text(_dates[field['key']] ?? 'Choose date'),
              enabled: !_busy,
              onTap: () => _perform(() async {
                final now = DateTime.now();
                final date = await showDatePicker(
                  context: context,
                  initialDate: now,
                  firstDate: DateTime(1900),
                  lastDate: DateTime(9999, 12, 31),
                );
                if (date == null || !mounted) return;
                setState(() {
                  _dates[field['key'] as String] = date
                      .toIso8601String()
                      .split('T')
                      .first;
                  _preview = null;
                });
              }),
            ),
        FilledButton(
          onPressed: !ready || _busy
              ? null
              : () => _perform(() async {
                  final id = Uri.encodeComponent(widget.script['id'] as String);
                  setState(() => _preview = null);
                  final response = await ref
                      .read(dioProvider)
                      .post<Map<String, dynamic>>(
                        '/api/v1/imports/scripts/$id/preview',
                        data: {'files': _files, 'dates': _dates},
                      );
                  if (mounted) setState(() => _preview = response.data);
                }),
          child: Text(_busy ? 'Working…' : 'Preview script'),
        ),
        if (_error case final error?) Text(error),
        if (_preview case final preview?) ...[
          Text(
            preview['has_issues'] == true
                ? 'Review the script’s issues before importing.'
                : 'Preview ready.',
          ),
          for (final file in (preview['files'] as Map<String, dynamic>).entries)
            TextButton(
              onPressed: _busy
                  ? null
                  : () => _perform(() async {
                      await ref.read(csvSaverProvider)(
                        file.key,
                        Uint8List.fromList(utf8.encode(file.value as String)),
                      );
                    }),
              child: Text('Download ${file.key}'),
            ),
        ],
      ],
    );
  }
}
