import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:url_launcher/url_launcher.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart' show languageCodes, languageName;

final _writingSettings = FutureProvider.autoDispose<WritingSettings>(
  (ref) => ref.watch(apiProvider).helpdesk.settings(),
);

class ProofreadingEditor extends ConsumerStatefulWidget {
  const ProofreadingEditor({
    required this.controller,
    required this.language,
    required this.decoration,
    super.key,
  });

  final TextEditingController controller;
  final String language;
  final InputDecoration decoration;

  @override
  ConsumerState<ProofreadingEditor> createState() => _ProofreadingEditorState();
}

class _ProofreadingEditorState extends ConsumerState<ProofreadingEditor> {
  bool _busy = false;
  String? _language;
  final _focus = FocusNode();
  static Future<void> _browserMenuRequest = Future.value();
  bool _requestedFlutterMenu = false;

  void _requestBrowserMenu(bool useFlutterMenu) {
    if (_requestedFlutterMenu == useFlutterMenu) return;
    _requestedFlutterMenu = useFlutterMenu;
    _browserMenuRequest = _browserMenuRequest
        .then(
          (_) => useFlutterMenu
              ? BrowserContextMenu.disableContextMenu()
              : BrowserContextMenu.enableContextMenu(),
        )
        .catchError((Object error) {
          debugPrint('Could not update the browser context menu: $error');
        });
    unawaited(_browserMenuRequest);
  }

  @override
  void initState() {
    super.initState();
    _focus.addListener(_updateBrowserMenu);
  }

  void _updateBrowserMenu() {
    if (!kIsWeb) return;
    final configuredTools = ref.read(_writingSettings).asData?.value.tools;
    _requestBrowserMenu(
      _focus.hasFocus && (configuredTools?.isNotEmpty ?? false),
    );
  }

  @override
  void dispose() {
    _focus.dispose();
    if (kIsWeb) _requestBrowserMenu(false);
    super.dispose();
  }

  void _notice(String message) =>
      ScaffoldMessenger.of(context)
          .showSnackBar(SnackBar(content: Text(message)));

  Future<void> _check() async {
    final original = widget.controller.text;
    if (_busy || original.trim().isEmpty) return;
    setState(() => _busy = true);
    try {
      final response = await ref
          .read(apiProvider)
          .helpdesk
          .check(
            body: ProofreadingInput(
              text: original,
              language: _language ?? widget.language,
            ),
          );
      if (!mounted) return;
      if (widget.controller.text != original) {
        _notice('Text changed. Run the check again.');
        return;
      }
      final matches = response.matches;
      if (matches.isEmpty) {
        _notice('No spelling or grammar suggestions.');
        return;
      }
      final replacement = await showDialog<({int start, int end, String text})>(
        context: context,
        builder: (context) => AlertDialog(
          title: const Text('Spelling and grammar'),
          content: SizedBox(
            width: 520,
            child: ListView(
              shrinkWrap: true,
              children: [
                for (final issue in matches)
                  ListTile(
                    title: Text(issue.message),
                    subtitle: Wrap(
                      spacing: 8,
                      children: [
                        for (final choice in issue.replacements)
                          TextButton(
                            onPressed: () => Navigator.pop(context, (
                              start: issue.offset,
                              end: issue.offset + issue.length,
                              text: choice.value,
                            )),
                            child: Text(
                              choice.value.isEmpty ? 'Remove' : choice.value,
                            ),
                          ),
                      ],
                    ),
                  ),
              ],
            ),
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(context),
              child: const Text('Close'),
            ),
          ],
        ),
      );
      if (!mounted || replacement == null) return;
      if (widget.controller.text != original) {
        _notice('Text changed. Run the check again.');
        return;
      }
      if (replacement.start < 0 ||
          replacement.end < replacement.start ||
          replacement.end > original.length) {
        return;
      }
      widget.controller.value = TextEditingValue(
        text: original.replaceRange(
          replacement.start,
          replacement.end,
          replacement.text,
        ),
        selection: TextSelection.collapsed(
          offset: replacement.start + replacement.text.length,
        ),
      );
    } on DioException {
      if (mounted) _notice('Could not check spelling and grammar.');
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _openTools(List<WritingTool> tools) async {
    final value = widget.controller.value;
    final selection = value.selection;
    if (!selection.isValid ||
        selection.isCollapsed ||
        selection.end > value.text.length) {
      _notice('Select text to open it in a writing tool.');
      return;
    }
    final text = selection.textInside(value.text);
    await showDialog<void>(
      context: context,
      builder: (context) => SimpleDialog(
        title: const Text('Writing tools'),
        children: [
          const Padding(
            padding: EdgeInsets.symmetric(horizontal: 24, vertical: 8),
            child: Text(
              'Copies the selected text. Paste it yourself if you want to share it with the external site.',
            ),
          ),
          for (final tool in tools)
            SimpleDialogOption(
              onPressed: () async {
                final url = Uri.tryParse(tool.url);
                if (url == null || url.scheme != 'https' || url.host.isEmpty) {
                  return;
                }
                Navigator.pop(context);
                // Start the web launch in the click handler to retain the user gesture.
                try {
                  final results = await Future.wait([
                    Clipboard.setData(ClipboardData(text: text))
                        .then((_) => true),
                    launchUrl(
                      url,
                      mode: LaunchMode.externalApplication,
                      webOnlyWindowName: '_blank',
                    ),
                  ]);
                  if (!results.last && mounted) {
                    _notice('Could not open the writing tool.');
                  }
                } catch (_) {
                  if (mounted) {
                    _notice('Could not open the tool or copy the selection.');
                  }
                }
              },
              child: Text(tool.label),
            ),
        ],
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    ref.listen(_writingSettings, (_, _) => _updateBrowserMenu());
    final settings = ref.watch(_writingSettings).asData?.value;
    final tools = settings?.tools ?? const [];
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        CallbackShortcuts(
          bindings: {
            if (tools.isNotEmpty) ...{
              const SingleActivator(
                LogicalKeyboardKey.keyY,
                control: true,
                shift: true,
              ): () =>
                  _openTools(tools),
              const SingleActivator(
                LogicalKeyboardKey.keyY,
                meta: true,
                shift: true,
              ): () =>
                  _openTools(tools),
            },
          },
          child: TextField(
            controller: widget.controller,
            focusNode: _focus,
            minLines: 4,
            maxLines: 12,
            decoration: widget.decoration,
            contextMenuBuilder: (context, state) =>
                AdaptiveTextSelectionToolbar.buttonItems(
                  anchors: state.contextMenuAnchors,
                  buttonItems: [
                    ...state.contextMenuButtonItems,
                    if (tools.isNotEmpty &&
                        !widget.controller.selection.isCollapsed)
                      ContextMenuButtonItem(
                        label: 'Writing tools',
                        onPressed: () {
                          ContextMenuController.removeAny();
                          _openTools(tools);
                        },
                      ),
                  ],
                ),
          ),
        ),
        Wrap(
          spacing: 8,
          children: [
            if (settings?.proofreading == true) ...[
              DropdownButton<String>(
                value: _language ?? '',
                items: [
                  DropdownMenuItem(
                    value: '',
                    child: Text(
                      'Editor language (${languageName(widget.language)})',
                    ),
                  ),
                  for (final code in {...languageCodes, ?_language})
                    DropdownMenuItem(
                      value: code,
                      child: Text(languageName(code)),
                    ),
                ],
                onChanged: _busy
                    ? null
                    : (language) => setState(
                        () => _language = language == '' ? null : language,
                      ),
              ),
              TextButton(
                onPressed: _busy ? null : _check,
                child: const Text('Check spelling and grammar'),
              ),
            ],
            if (tools.isNotEmpty)
              Tooltip(
                message: 'Ctrl/Cmd+Shift+Y',
                child: TextButton(
                  onPressed: () => _openTools(tools),
                  child: const Text('Writing tools'),
                ),
              ),
          ],
        ),
      ],
    );
  }
}
