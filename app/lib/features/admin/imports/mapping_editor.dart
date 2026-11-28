import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../../app/api.dart';
import '../../../l10n/l10n.dart';
import '../../../shared/actions.dart';
import '../../../shared/app_icons.dart';
import 'import_wizard.dart';
import 'mapping_logic.dart';

/// Step 3: one row per file column with the field it fills, saved mappings and the rules that
/// block continuing (the key column must be mapped, a field only once).
class MappingEditor extends ConsumerWidget {
  const MappingEditor({super.key});

  // Value of the "Ignore" entry: a dropdown cannot select a null value.
  static const ignore = '';

  Future<void> _openSaved(BuildContext context) => showDialog<void>(
    context: context,
    builder: (_) => const _SavedMappingsDialog(),
  );

  Future<void> _save(BuildContext context, WidgetRef ref) async {
    final l = context.l10n;
    final s = ref.read(importWizardProvider);
    final name = await showDialog<String>(
      context: context,
      builder: (_) => _NameDialog(initial: s.proposedFrom ?? ''),
    );
    if (name == null || name.isEmpty || !context.mounted) return;
    final exists = s.saved.any((m) => m.name == name);
    if (exists) {
      final sure = await showDialog<bool>(
        context: context,
        builder: (ctx) => AlertDialog(
          title: Text(l.impOverwriteTitle),
          content: Text(l.impOverwriteBody(name)),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(ctx, false),
              child: Text(l.cancel),
            ),
            FilledButton(
              key: const ValueKey('imp-overwrite-confirm'),
              onPressed: () => Navigator.pop(ctx, true),
              child: Text(l.impOverwriteAction),
            ),
          ],
        ),
      );
      if (sure != true || !context.mounted) return;
    }
    await runAction(
      context,
      () => ref.read(importWizardProvider.notifier).saveMapping(name),
      success: l.impMappingSaved(name),
    );
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final s = ref.watch(importWizardProvider);
    final wizard = ref.read(importWizardProvider.notifier);
    final entity = s.entity!;
    final preview = s.preview!;
    final check = s.check!;
    final scheme = Theme.of(context).colorScheme;
    final keys = keyColumns(entity);
    final required = {
      for (final c in entity.columns)
        if (c.requiredValue) c.name,
    };
    // The plain columns, and of a per-language family the member this file column names.
    // The field already chosen for the column (e.g. `name_fr` from a saved mapping for a file
    // column named otherwise) is always offered, so the list shows what will be applied.
    List<String> fieldOptions(int i) {
      final options = columnFieldOptions(entity, preview.columns[i]);
      final chosen = s.fields[i];
      return [
        ...options,
        if (chosen != null && !options.contains(chosen)) chosen,
      ];
    }

    Widget dropdown(int i) {
      final field = s.fields[i];
      final dup = field != null && check.duplicates.contains(field);
      return DropdownButtonFormField<String>(
        key: ValueKey('imp-field-$i-$field'),
        isExpanded: true,
        initialValue: field ?? ignore,
        decoration: InputDecoration(
          labelText: l.impColField,
          isDense: true,
          errorText: dup ? l.impDuplicateField(field) : null,
          errorMaxLines: 3,
        ),
        items: [
          DropdownMenuItem(
            value: ignore,
            child: Text(
              l.impIgnore,
              style: TextStyle(color: scheme.onSurfaceVariant),
            ),
          ),
          for (final name in fieldOptions(i))
            DropdownMenuItem(
              value: name,
              child: Text(
                [
                  name,
                  if (keys.contains(name)) '(${l.impKeyBadge})',
                  if (required.contains(name)) '*',
                ].join(' '),
                overflow: TextOverflow.ellipsis,
              ),
            ),
        ],
        onChanged: (v) =>
            wizard.setField(i, (v == null || v == ignore) ? null : v),
      );
    }

    String sample(int i) {
      for (final r in preview.rows) {
        if (i < r.length && r[i].trim().isNotEmpty) return r[i];
      }
      return '';
    }

    Widget fileColumn(int i) => Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          preview.columns[i],
          style: Theme.of(context).textTheme.titleSmall,
          overflow: TextOverflow.ellipsis,
        ),
        Text(
          sample(i).isEmpty ? '—' : '${l.impColSample}: ${sample(i)}',
          style: Theme.of(context).textTheme.bodySmall
              ?.copyWith(color: scheme.onSurfaceVariant),
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
        ),
      ],
    );

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Wrap(
          spacing: 8,
          runSpacing: 8,
          children: [
            OutlinedButton.icon(
              key: const ValueKey('imp-saved-mappings'),
              onPressed: () => _openSaved(context),
              icon: const Icon(AppIcons.bookmark),
              label: Text(l.impMappingsMenu),
            ),
            OutlinedButton.icon(
              key: const ValueKey('imp-save-mapping'),
              onPressed: () => _save(context, ref),
              icon: const Icon(AppIcons.save),
              label: Text(l.impSaveMapping),
            ),
          ],
        ),
        if (s.savedError != null)
          Padding(
            padding: const EdgeInsets.only(top: 8),
            child: Text(
              errorMessage(s.savedError!),
              style: TextStyle(color: scheme.error),
            ),
          ),
        const SizedBox(height: 8),
        Text(
          s.proposedFrom != null
              ? l.impProposalSaved(s.proposedFrom!)
              : l.impProposalByName,
          style: Theme.of(context).textTheme.bodySmall,
        ),
        const SizedBox(height: 12),
        LayoutBuilder(
          builder: (context, c) {
            final wide = c.maxWidth >= 640;
            return Column(
              children: [
                for (var i = 0; i < preview.columns.length; i++)
                  Padding(
                    key: ValueKey('imp-row-$i'),
                    padding: const EdgeInsets.symmetric(vertical: 6),
                    child: wide
                        ? Row(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Expanded(flex: 3, child: fileColumn(i)),
                              const SizedBox(width: 12),
                              Expanded(flex: 3, child: dropdown(i)),
                            ],
                          )
                        : Column(
                            crossAxisAlignment: CrossAxisAlignment.stretch,
                            children: [
                              fileColumn(i),
                              const SizedBox(height: 6),
                              dropdown(i),
                            ],
                          ),
                  ),
              ],
            );
          },
        ),
        const SizedBox(height: 8),
        Text(
          '* ${l.impRequiredNew}',
          style: Theme.of(context).textTheme.bodySmall,
        ),
        const SizedBox(height: 8),
        const SizedBox(height: 8),
        _FixedValues(entity: entity, fixed: s.fixed),
        const SizedBox(height: 8),
        if (check.keyMissing)
          _Note(
            icon: AppIcons.error,
            color: scheme.error,
            text: l.impKeyMissing(check.missingKeys.join(', ')),
          ),
        for (final f in check.duplicates)
          _Note(
            icon: AppIcons.error,
            color: scheme.error,
            text: l.impDuplicateField(f),
          ),
        for (final g in check.unmetGroups)
          _Note(
            icon: AppIcons.warningAmber,
            color: scheme.tertiary,
            text: l.impNeedOneOf(g.join(', ')),
          ),
        if (check.unmappedRequired.isNotEmpty)
          _Note(
            icon: AppIcons.warningAmber,
            color: scheme.tertiary,
            text: l.impUnmappedRequired(check.unmappedRequired.join(', ')),
          ),
        if (check.unmapped.isEmpty)
          _Note(
            icon: AppIcons.checkCircle,
            color: scheme.primary,
            text: l.impAllMapped,
          )
        else
          _Note(
            icon: AppIcons.info,
            color: scheme.onSurfaceVariant,
            text: l.impUnmapped(check.unmapped.join(', ')),
          ),
      ],
    );
  }
}

/// Fields that get one value in every row instead of a file column (ADR 0100).
class _FixedValues extends ConsumerWidget {
  const _FixedValues({required this.entity, required this.fixed});
  final ImportDescription entity;
  final Map<String, String> fixed;

  Future<void> _add(BuildContext context, WidgetRef ref) async {
    final result = await showDialog<(String, String)>(
      context: context,
      builder: (_) => _FixedValueDialog(
        fields: [
          for (final c in fixableColumns(entity))
            if (!fixed.containsKey(c.name)) c,
        ],
      ),
    );
    if (result == null) return;
    ref.read(importWizardProvider.notifier).setFixed(result.$1, result.$2);
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final theme = Theme.of(context);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(l.impFixedValues, style: theme.textTheme.titleSmall),
        Text(
          l.impFixedHelp,
          style: theme.textTheme.bodySmall?.copyWith(
            color: theme.colorScheme.onSurfaceVariant,
          ),
        ),
        for (final e in fixed.entries)
          ListTile(
            key: ValueKey('imp-fixed-${e.key}'),
            contentPadding: EdgeInsets.zero,
            dense: true,
            title: Text(e.key),
            subtitle: Text(e.value, overflow: TextOverflow.ellipsis),
            trailing: IconButton(
              key: ValueKey('imp-fixed-remove-${e.key}'),
              tooltip: l.impRemoveFixed(e.key),
              icon: const Icon(AppIcons.delete),
              onPressed: () =>
                  ref.read(importWizardProvider.notifier).removeFixed(e.key),
            ),
          ),
        const SizedBox(height: 4),
        OutlinedButton.icon(
          key: const ValueKey('imp-add-fixed'),
          onPressed: () => _add(context, ref),
          icon: const Icon(AppIcons.add),
          label: Text(l.impAddFixed),
        ),
      ],
    );
  }
}

/// Asks for a field and the value it gets in every row. A date field gets a date picker, so the
/// value is always written as the server reads it (`YYYY-MM-DD`).
class _FixedValueDialog extends StatefulWidget {
  const _FixedValueDialog({required this.fields});
  final List<ImportColumn> fields;

  @override
  State<_FixedValueDialog> createState() => _FixedValueDialogState();
}

class _FixedValueDialogState extends State<_FixedValueDialog> {
  late ImportColumn? _field = widget.fields.firstOrNull;
  final _value = TextEditingController();

  @override
  void dispose() {
    _value.dispose();
    super.dispose();
  }

  bool get _isDate => _field?.kind == ColumnKind.date;

  bool get _ok => _field != null && _value.text.trim().isNotEmpty;

  Future<void> _pickDate() async {
    final current = DateTime.tryParse(_value.text.trim());
    final now = DateTime.now();
    final d = await showDatePicker(
      context: context,
      initialDate: current ?? DateTime(now.year, now.month, now.day),
      firstDate: DateTime(2000),
      lastDate: DateTime(2100),
    );
    if (d == null) return;
    String two(int n) => n.toString().padLeft(2, '0');
    setState(() => _value.text = '${d.year}-${two(d.month)}-${two(d.day)}');
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(l.impAddFixed),
      content: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          DropdownButtonFormField<String>(
            key: const ValueKey('imp-fixed-field'),
            isExpanded: true,
            initialValue: _field?.name,
            decoration: InputDecoration(labelText: l.impColField),
            items: [
              for (final f in widget.fields)
                DropdownMenuItem(value: f.name, child: Text(f.name)),
            ],
            onChanged: (v) => setState(() {
              final next = widget.fields.firstWhere((f) => f.name == v);
              // A typed value does not carry over between a date and another kind of field.
              if ((next.kind == ColumnKind.date) != _isDate) _value.clear();
              _field = next;
            }),
          ),
          const SizedBox(height: 12),
          TextField(
            key: const ValueKey('imp-fixed-value'),
            controller: _value,
            readOnly: _isDate,
            onTap: _isDate ? _pickDate : null,
            decoration: InputDecoration(
              labelText: l.impFixedValue,
              hintText: _isDate ? l.impFixedDateHint : null,
              suffixIcon: _isDate
                  ? IconButton(
                      key: const ValueKey('imp-fixed-pick-date'),
                      tooltip: l.impPickDate,
                      icon: const Icon(AppIcons.event),
                      onPressed: _pickDate,
                    )
                  : null,
            ),
            onChanged: (_) => setState(() {}),
          ),
        ],
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('imp-fixed-ok'),
          onPressed: _ok
              ? () => Navigator.pop(context, (_field!.name, _value.text.trim()))
              : null,
          child: Text(l.save),
        ),
      ],
    );
  }
}

class _Note extends StatelessWidget {
  const _Note({required this.icon, required this.color, required this.text});
  final IconData icon;
  final Color color;
  final String text;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.symmetric(vertical: 2),
    child: Semantics(
      liveRegion: true,
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Icon(icon, size: 18, color: color),
          const SizedBox(width: 8),
          Expanded(child: Text(text)),
        ],
      ),
    ),
  );
}

/// Asks for the name to save the mapping under.
class _NameDialog extends StatefulWidget {
  const _NameDialog({required this.initial});
  final String initial;

  @override
  State<_NameDialog> createState() => _NameDialogState();
}

class _NameDialogState extends State<_NameDialog> {
  late final _name = TextEditingController(text: widget.initial);

  @override
  void dispose() {
    _name.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(l.impSaveMapping),
      content: TextField(
        key: const ValueKey('imp-mapping-name'),
        controller: _name,
        autofocus: true,
        decoration: InputDecoration(labelText: l.impMappingName),
        onSubmitted: (v) => Navigator.pop(context, v.trim()),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('imp-mapping-name-ok'),
          onPressed: () => Navigator.pop(context, _name.text.trim()),
          child: Text(l.save),
        ),
      ],
    );
  }
}

/// The saved mappings of the entity: tap one to take it, or delete it.
class _SavedMappingsDialog extends ConsumerWidget {
  const _SavedMappingsDialog();

  Future<void> _delete(
    BuildContext context,
    WidgetRef ref,
    ImportMapping m,
  ) async {
    final l = context.l10n;
    final sure = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(l.delete),
        content: Text(l.impDeleteMappingConfirm(m.name)),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx, false),
            child: Text(l.cancel),
          ),
          FilledButton(
            key: const ValueKey('imp-delete-mapping-confirm'),
            onPressed: () => Navigator.pop(ctx, true),
            child: Text(l.delete),
          ),
        ],
      ),
    );
    if (sure != true || !context.mounted) return;
    await runAction(
      context,
      () => ref.read(importWizardProvider.notifier).deleteMapping(m),
      success: l.impMappingDeleted(m.name),
    );
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final s = ref.watch(importWizardProvider);
    return AlertDialog(
      title: Text(l.impMappingsMenu),
      content: SizedBox(
        width: 420,
        child: s.savedLoading
            ? const LinearProgressIndicator()
            : s.saved.isEmpty
            ? Text(l.impNoMappings)
            : ListView(
                shrinkWrap: true,
                children: [
                  for (final m in s.saved)
                    ListTile(
                      key: ValueKey('imp-mapping-${m.name}'),
                      contentPadding: EdgeInsets.zero,
                      title: Text(m.name, overflow: TextOverflow.ellipsis),
                      onTap: () {
                        ref.read(importWizardProvider.notifier).useMapping(m);
                        Navigator.pop(context);
                      },
                      trailing: IconButton(
                        key: ValueKey('imp-mapping-delete-${m.name}'),
                        tooltip: l.impDeleteMapping(m.name),
                        icon: const Icon(AppIcons.delete),
                        onPressed: () => _delete(context, ref, m),
                      ),
                    ),
                ],
              ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.close),
        ),
      ],
    );
  }
}
