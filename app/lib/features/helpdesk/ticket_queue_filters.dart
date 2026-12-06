import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import 'ticket_screen.dart' show teamsProvider;

final _tagsProvider = FutureProvider.autoDispose<List<TagCount>>(
  (ref) => ref.watch(apiProvider).helpdesk.listTags(),
);

typedef TicketQueueFilters = ({String? team, String? sla, String? tag});

/// Shared team, SLA and tag controls for the ticket list and board.
class TicketQueueFilterBar extends ConsumerWidget {
  const TicketQueueFilterBar({
    super.key,
    required this.filters,
    required this.onChanged,
  });

  final TicketQueueFilters filters;
  final ValueChanged<TicketQueueFilters> onChanged;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final teams = ref.watch(teamsProvider).value ?? const <Team>[];
    final tags = ref.watch(_tagsProvider).value ?? const <TagCount>[];
    final selectedTag = filters.tag;
    return Wrap(
      spacing: 8,
      runSpacing: 4,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: [
        DropdownButton<String?>(
          key: const ValueKey('filter-team'),
          value: teams.any((t) => t.id == filters.team) ? filters.team : null,
          items: [
            DropdownMenuItem<String?>(value: null, child: Text(l.allTeams)),
            for (final t in teams)
              DropdownMenuItem<String?>(value: t.id, child: Text(t.name)),
          ],
          onChanged: (v) =>
              onChanged((team: v, sla: filters.sla, tag: filters.tag)),
        ),
        DropdownButton<String?>(
          key: const ValueKey('filter-sla'),
          value: filters.sla,
          items: [
            DropdownMenuItem<String?>(value: null, child: Text(l.slaFilterAny)),
            DropdownMenuItem<String?>(
              value: 'breached',
              child: Text(l.slaBreached),
            ),
            DropdownMenuItem<String?>(
              value: 'at_risk',
              child: Text(l.slaAtRisk),
            ),
          ],
          onChanged: (v) =>
              onChanged((team: filters.team, sla: v, tag: filters.tag)),
        ),
        if (tags.isNotEmpty || selectedTag != null)
          DropdownButton<String?>(
            key: const ValueKey('filter-tag'),
            value: selectedTag,
            items: [
              DropdownMenuItem<String?>(value: null, child: Text(l.allTags)),
              if (selectedTag != null && !tags.any((t) => t.tag == selectedTag))
                DropdownMenuItem<String?>(
                  value: selectedTag,
                  child: Text(selectedTag),
                ),
              for (final t in tags)
                DropdownMenuItem<String?>(
                  value: t.tag,
                  child: Text('${t.tag} (${t.count})'),
                ),
            ],
            onChanged: (v) =>
                onChanged((team: filters.team, sla: filters.sla, tag: v)),
          ),
      ],
    );
  }
}
