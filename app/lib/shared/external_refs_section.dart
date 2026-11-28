import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../app/api.dart';
import '../l10n/l10n.dart';
import 'actions.dart';
import 'app_icons.dart';

/// Which record's references to show: the entity key (`products`, `customers`) and its id.
typedef ExternalRefsKey = ({String entity, String recordId});

/// The external references (ADR 0103) of one record, by source and id.
final externalRefsProvider = FutureProvider.autoDispose
    .family<List<ExternalRef>, ExternalRefsKey>(
      (ref, key) => ref
          .watch(apiProvider)
          .imports
          .listExternalRefs(entity: key.entity, recordId: key.recordId),
    );

/// `source: id`, how a reference is shown.
String externalRefLabel(ExternalRef r) => '${r.source}: ${r.externalId}';

/// The ids a record had in other systems, stored by an import (ADR 0103): read-only, with a
/// remove button for [canWrite]. Shows nothing while there are none (or they cannot be read).
class ExternalRefsSection extends ConsumerWidget {
  const ExternalRefsSection({
    super.key,
    required this.entity,
    required this.recordId,
    required this.canWrite,
  });

  /// The entity key: `products` or `customers`.
  final String entity;
  final String recordId;
  final bool canWrite;

  ExternalRefsKey get _key => (entity: entity, recordId: recordId);

  Future<void> _delete(
    BuildContext context,
    WidgetRef ref,
    ExternalRef r,
  ) async {
    final l = context.l10n;
    final sure = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(l.extRefsDelete(r.externalId)),
        content: Text(l.extRefsDeleteConfirm(r.externalId, r.source)),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx, false),
            child: Text(l.cancel),
          ),
          FilledButton(
            key: const ValueKey('ext-ref-delete-confirm'),
            onPressed: () => Navigator.pop(ctx, true),
            child: Text(l.delete),
          ),
        ],
      ),
    );
    if (sure != true || !context.mounted) return;
    final api = ref.read(apiProvider).imports;
    final ok = await runAction(
      context,
      () => api.deleteExternalRef(id: r.id),
      success: l.extRefsDeleted,
    );
    if (ok && context.mounted) ref.invalidate(externalRefsProvider(_key));
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final refs = ref.watch(externalRefsProvider(_key)).value ?? const [];
    if (refs.isEmpty) return const SizedBox.shrink();
    final l = context.l10n;
    final theme = Theme.of(context);
    return Padding(
      key: const ValueKey('ext-refs'),
      padding: const EdgeInsets.only(top: 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            l.extRefsTitle,
            style: theme.textTheme.labelSmall?.copyWith(
              color: theme.colorScheme.outline,
            ),
          ),
          Wrap(
            spacing: 8,
            runSpacing: 4,
            children: [
              for (final r in refs)
                InputChip(
                  key: ValueKey('ext-ref-${r.id}'),
                  label: Text(externalRefLabel(r)),
                  onDeleted: canWrite ? () => _delete(context, ref, r) : null,
                  deleteIcon: const Icon(AppIcons.close, size: 18),
                  deleteButtonTooltipMessage: l.extRefsDelete(r.externalId),
                ),
            ],
          ),
        ],
      ),
    );
  }
}
