import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../../l10n/l10n.dart';
import 'check_apply_steps.dart';
import 'import_steps.dart';
import 'import_scripts.dart';
import 'import_wizard.dart';
import 'job_history.dart';
import 'mapping_editor.dart';

/// Administration, tab "Import" (`imports.admin`): a new import in five numbered sections on one
/// page (file, what and where, columns, check, import), and the history of the runs.
class ImportsPage extends ConsumerStatefulWidget {
  const ImportsPage({super.key, this.initialEntity});

  /// The entity chosen in step 2 once a file is uploaded, unless the person picks another.
  final String? initialEntity;

  @override
  ConsumerState<ImportsPage> createState() => _ImportsPageState();
}

class _ImportsPageState extends ConsumerState<ImportsPage> {
  bool _history = false;

  @override
  void initState() {
    super.initState();
    final e = widget.initialEntity;
    if (e != null) ref.read(importWizardProvider.notifier).preferEntity(e);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    // Watched here, not in the sections, so that leaving the page ends the polling of a job.
    final s = ref.watch(importWizardProvider);
    final columnsReady = s.mappable;
    final checkReady = columnsReady && s.mappingOk;
    // Why a closed step is closed: the first earlier step that is not finished, and for the
    // columns step the rules that block it, so nobody has to guess what to do next.
    String? waitHint(int step) {
      if (s.file == null) return l.impWaitStep(1);
      if (!columnsReady) return step > 2 ? l.impWaitStep(2) : null;
      final check = s.check!;
      if (check.blocked) {
        return [
          l.impWaitStep(3),
          if (check.keyMissing) l.impWaitKeys(check.missingKeys.join(', ')),
          for (final f in check.duplicates) l.impDuplicateField(f),
        ].join(' ');
      }
      if (s.staleFilters.isNotEmpty) {
        return [
          l.impWaitStep(3),
          for (final f in s.staleFilters) l.impConditionColumnMissing(f.column),
        ].join(' ');
      }
      if (step == 5 && s.dry.job == null) return l.impWaitCheck;
      return null;
    }

    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
          child: Align(
            alignment: Alignment.centerLeft,
            child: SegmentedButton<bool>(
              key: const ValueKey('imp-view'),
              showSelectedIcon: false,
              segments: [
                ButtonSegment(value: false, label: Text(l.impNew)),
                ButtonSegment(value: true, label: Text(l.impHistory)),
              ],
              selected: {_history},
              onSelectionChanged: (v) => setState(() => _history = v.first),
            ),
          ),
        ),
        Expanded(
          child: _history
              ? const JobHistory()
              : Align(
                  alignment: Alignment.topCenter,
                  child: ConstrainedBox(
                    constraints: const BoxConstraints(maxWidth: 960),
                    child: ListView(
                      padding: const EdgeInsets.all(16),
                      children: [
                        const ImportScripts(),
                        _Section(
                          number: 1,
                          title: l.impStepFile,
                          done: s.file != null,
                          child: const FileStep(),
                        ),
                        _Section(
                          number: 2,
                          title: l.impStepWhat,
                          done: columnsReady,
                          hint: waitHint(2),
                          child: s.file == null ? null : const WhatStep(),
                        ),
                        _Section(
                          number: 3,
                          title: l.impStepColumns,
                          done: checkReady,
                          hint: waitHint(3),
                          child: columnsReady ? const MappingEditor() : null,
                        ),
                        _Section(
                          number: 4,
                          title: l.impStepCheck,
                          done: s.checkedClean,
                          hint: waitHint(4),
                          child: checkReady ? const CheckStep() : null,
                        ),
                        _Section(
                          number: 5,
                          title: l.impStepApply,
                          done: s.apply.job?.status == 'done',
                          hint: waitHint(5),
                          child: checkReady && s.dry.job != null
                              ? const ApplyStep()
                              : null,
                        ),
                      ],
                    ),
                  ),
                ),
        ),
      ],
    );
  }
}

/// A numbered section; without a [child] (an earlier step is not finished) the title shows with
/// the [hint] that says what is still to do first.
class _Section extends StatelessWidget {
  const _Section({
    required this.number,
    required this.title,
    required this.done,
    required this.child,
    this.hint,
  });
  final int number;
  final String title;
  final bool done;
  final Widget? child;
  final String? hint;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final active = child != null;
    return Padding(
      padding: const EdgeInsets.only(bottom: 16),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          ExcludeSemantics(
            child: CircleAvatar(
              radius: 14,
              backgroundColor: done
                  ? scheme.primary
                  : active
                  ? scheme.primaryContainer
                  : scheme.surfaceContainerHighest,
              foregroundColor: done
                  ? scheme.onPrimary
                  : active
                  ? scheme.onPrimaryContainer
                  : scheme.onSurfaceVariant,
              child: Text('$number'),
            ),
          ),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Semantics(
                  header: true,
                  child: Padding(
                    padding: const EdgeInsets.only(top: 3),
                    child: Text(
                      '$number. $title',
                      style: Theme.of(context).textTheme.titleMedium?.copyWith(
                        color: active ? null : scheme.onSurfaceVariant,
                      ),
                    ),
                  ),
                ),
                if (child != null) ...[
                  const SizedBox(height: 12),
                  child!,
                ] else if (hint != null)
                  Padding(
                    padding: const EdgeInsets.only(top: 4),
                    child: Semantics(
                      liveRegion: true,
                      child: Text(
                        hint!,
                        key: ValueKey('imp-wait-$number'),
                        style: Theme.of(context).textTheme.bodyMedium
                            ?.copyWith(color: scheme.onSurfaceVariant),
                      ),
                    ),
                  ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}
