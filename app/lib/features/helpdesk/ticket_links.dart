import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';

/// The tickets linked to this one (A9): the bundle it belongs to or heads, related tickets and
/// duplicates, each with the state of the other ticket. Links show in both tickets; this card
/// loads them again whenever [refreshVersion] changes (a colleague changed a link).
class TicketLinksCard extends ConsumerStatefulWidget {
  const TicketLinksCard({
    super.key,
    required this.ticketId,
    required this.number,
    required this.canWrite,
    required this.canReply,
    this.refreshVersion = 0,
    this.onTicketChanged,
  });

  final String ticketId;
  final String number;
  final bool canWrite;
  final bool canReply;
  final int refreshVersion;
  final ValueChanged<TicketDetail>? onTicketChanged;

  @override
  ConsumerState<TicketLinksCard> createState() => _TicketLinksCardState();
}

class _TicketLinksCardState extends ConsumerState<TicketLinksCard> {
  TicketLinks? _links;
  String? _error;

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void didUpdateWidget(TicketLinksCard old) {
    super.didUpdateWidget(old);
    if (old.refreshVersion != widget.refreshVersion) _load();
  }

  Future<void> _load() async {
    try {
      final links = await ref
          .read(apiProvider)
          .helpdesk
          .listLinks(id: widget.ticketId);
      if (mounted) {
        setState(() {
          _links = links;
          _error = null;
        });
      }
    } catch (e) {
      if (mounted) setState(() => _error = errorMessage(e));
    }
  }

  Future<void> _add() async {
    final links = await showDialog<TicketLinks>(
      context: context,
      builder: (_) =>
          _AddLinkDialog(ticketId: widget.ticketId, number: widget.number),
    );
    if (links != null && mounted) {
      setState(() => _links = links);
      if (links.ticket != null) widget.onTicketChanged?.call(links.ticket!);
    }
  }

  Future<void> _remove(LinkedTicket t) async {
    try {
      final links = await ref
          .read(apiProvider)
          .helpdesk
          .removeLink(id: widget.ticketId, linkId: t.linkId);
      if (mounted) setState(() => _links = links);
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text(errorMessage(e))));
      }
    }
  }

  Future<void> _update() async {
    await showDialog<void>(
      context: context,
      builder: (_) => _BundleUpdateDialog(ticketId: widget.ticketId),
    );
    if (mounted) _load();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final links = _links;
    final empty =
        links != null &&
        links.parent == null &&
        links.children.isEmpty &&
        links.related.isEmpty &&
        links.duplicateOf == null &&
        links.duplicates.isEmpty;
    return Column(
      key: const ValueKey('ticket-links'),
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        // A wrapping header: the side panel is narrow and the button label long in some languages.
        Wrap(
          alignment: WrapAlignment.spaceBetween,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            Text(l.linksTitle, style: theme.textTheme.titleSmall),
            if (widget.canWrite)
              TextButton.icon(
                key: const ValueKey('add-link'),
                onPressed: _add,
                icon: const Icon(AppIcons.link, size: 18),
                label: Text(l.linksAdd),
              ),
          ],
        ),
        if (_error != null)
          Text(_error!, style: TextStyle(color: theme.colorScheme.error))
        else if (links == null)
          const Padding(
            padding: EdgeInsets.all(8),
            child: LinearProgressIndicator(),
          )
        else if (empty)
          Text(l.linksNone, style: theme.textTheme.bodySmall)
        else ...[
          if (links.parent != null)
            _Group(
              title: l.linksParent,
              members: [links.parent!],
              onRemove: widget.canWrite ? _remove : null,
            ),
          if (links.children.isNotEmpty)
            _Group(
              title: l.linksChildren,
              summary: l.linksBundleProgress(
                links.children.where((c) => _isOpen(c)).length,
                links.children.length,
              ),
              members: links.children,
              onRemove: widget.canWrite ? _remove : null,
              action: widget.canWrite
                  ? FilledButton.tonalIcon(
                      key: const ValueKey('bundle-update'),
                      onPressed: _update,
                      icon: const Icon(AppIcons.send, size: 18),
                      label: Text(l.bundleUpdate),
                    )
                  : null,
            ),
          if (links.related.isNotEmpty)
            _Group(
              title: l.linksRelated,
              members: links.related,
              onRemove: widget.canWrite ? _remove : null,
            ),
          if (links.duplicateOf != null)
            _Group(
              title: l.linksDuplicateOf,
              members: [links.duplicateOf!],
              onRemove: widget.canWrite ? _remove : null,
            ),
          if (links.duplicates.isNotEmpty)
            _Group(
              title: l.linksDuplicates,
              members: links.duplicates,
              onRemove: widget.canWrite ? _remove : null,
            ),
        ],
      ],
    );
  }
}

/// A bundled ticket still needs work unless it is closed or merged away.
bool _isOpen(LinkedTicket t) => t.status != 'closed' && !t.merged;

class _Group extends StatelessWidget {
  const _Group({
    required this.title,
    required this.members,
    this.summary,
    this.onRemove,
    this.action,
  });

  final String title;
  final String? summary;
  final List<LinkedTicket> members;
  final void Function(LinkedTicket)? onRemove;
  final Widget? action;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.only(top: 6),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            summary == null ? title : '$title · $summary',
            style: theme.textTheme.labelLarge,
          ),
          for (final t in members)
            ListTile(
              key: ValueKey('link-${t.ticketId}'),
              dense: true,
              contentPadding: EdgeInsets.zero,
              title: Text(
                '${t.number} · ${t.subject}',
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
              ),
              subtitle: Text(
                [
                  t.merged ? l.linksMerged : l.ticketStatus(t.status),
                  if (t.customerName != null) t.customerName!,
                  if (t.ownerName != null) t.ownerName!,
                ].join(' · '),
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
              ),
              onTap: () => context.push('/helpdesk/${t.ticketId}'),
              trailing: onRemove == null
                  ? null
                  : IconButton(
                      key: ValueKey('unlink-${t.ticketId}'),
                      tooltip: l.linksRemove,
                      icon: const Icon(AppIcons.linkOff, size: 18),
                      onPressed: () => onRemove!(t),
                    ),
            ),
          if (action != null)
            Align(alignment: Alignment.centerLeft, child: action),
        ],
      ),
    );
  }
}

// ---------------------------------------------------------------------------------------------
// Add a link
// ---------------------------------------------------------------------------------------------

class _AddLinkDialog extends ConsumerStatefulWidget {
  const _AddLinkDialog({required this.ticketId, required this.number});
  final String ticketId;
  final String number;

  @override
  ConsumerState<_AddLinkDialog> createState() => _AddLinkDialogState();
}

class _AddLinkDialogState extends ConsumerState<_AddLinkDialog> {
  final _search = TextEditingController();
  LinkRelation _relation = LinkRelation.related;
  List<Ticket>? _found;
  String? _target;
  String? _error;
  bool _busy = false;

  @override
  void initState() {
    super.initState();
    _find();
  }

  @override
  void dispose() {
    _search.dispose();
    super.dispose();
  }

  Future<void> _find() async {
    try {
      final q = _search.text.trim();
      final page = await ref
          .read(apiProvider)
          .helpdesk
          .listTickets(q: q.isEmpty ? null : q, limit: 30);
      if (mounted) {
        setState(
          () => _found = [
            for (final t in page.items)
              if (t.id != widget.ticketId && t.mergedIntoId == null) t,
          ],
        );
      }
    } catch (e) {
      // Show the error instead of a spinner that never ends.
      if (mounted) {
        setState(() {
          _error = errorMessage(e);
          _found = const [];
        });
      }
    }
  }

  Future<void> _link() async {
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final links = await ref
          .read(apiProvider)
          .helpdesk
          .addLink(
            id: widget.ticketId,
            body: LinkInput(targetId: _target!, relation: _relation),
          );
      if (mounted) Navigator.pop(context, links);
    } catch (e) {
      if (mounted) {
        setState(() {
          _busy = false;
          _error = errorMessage(e);
        });
      }
    }
  }

  String _relationLabel(LinkRelation r) {
    final l = context.l10n;
    return switch (r) {
      LinkRelation.child => l.linksRelationChild,
      LinkRelation.parent => l.linksRelationParent,
      LinkRelation.related => l.linksRelationRelated,
      LinkRelation.duplicateOf => l.linksRelationDuplicateOf,
      LinkRelation.duplicatedBy => l.linksRelationDuplicatedBy,
      LinkRelation.$unknown => '',
    };
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final found = _found;
    return AlertDialog(
      title: Text('${l.linksAdd.replaceAll('…', '')} · ${widget.number}'),
      content: SizedBox(
        width: 520,
        height: 420,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            DropdownButtonFormField<LinkRelation>(
              key: const ValueKey('link-relation'),
              isExpanded: true,
              initialValue: _relation,
              items: [
                for (final r in LinkRelation.values)
                  if (r != LinkRelation.$unknown)
                    DropdownMenuItem(
                      value: r,
                      child: Text(
                        _relationLabel(r),
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
              ],
              onChanged: (r) => setState(() => _relation = r ?? _relation),
            ),
            const SizedBox(height: 8),
            TextField(
              key: const ValueKey('link-search'),
              controller: _search,
              decoration: InputDecoration(
                labelText: l.linksSearch,
                prefixIcon: const Icon(AppIcons.search),
              ),
              onSubmitted: (_) => _find(),
            ),
            const SizedBox(height: 8),
            Expanded(
              child: found == null
                  ? const Center(child: CircularProgressIndicator())
                  : found.isEmpty
                  ? (_error == null ? Text(l.linksNoMatches) : const SizedBox())
                  : ListView(
                      children: [
                        for (final t in found)
                          ListTile(
                            key: ValueKey('pick-${t.id}'),
                            dense: true,
                            selected: _target == t.id,
                            selectedTileColor: Theme.of(context)
                                .colorScheme
                                .primaryContainer,
                            title: Text('${t.number} · ${t.subject}'),
                            subtitle: Text(
                              [
                                l.ticketStatus(t.status),
                                if (t.customerName != null) t.customerName!,
                              ].join(' · '),
                            ),
                            trailing: _target == t.id
                                ? const Icon(AppIcons.check)
                                : null,
                            onTap: () => setState(() => _target = t.id),
                          ),
                      ],
                    ),
            ),
            if (_error != null)
              Text(
                _error!,
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('confirm-link'),
          onPressed: _target == null || _busy ? null : _link,
          child: Text(l.linksAddAction),
        ),
      ],
    );
  }
}

// ---------------------------------------------------------------------------------------------
// Bundle update: a reply, a note or a status for every ticket in the bundle, previewed first
// ---------------------------------------------------------------------------------------------

/// Offers the parent-only and previewed child close paths from a ticket save.
Future<void> showBundleClosure(
  BuildContext context, {
  required String ticketId,
  required Future<bool> Function() closeParent,
}) => showDialog<void>(
  context: context,
  barrierDismissible: false,
  builder: (_) =>
      _BundleUpdateDialog(ticketId: ticketId, closeParent: closeParent),
);

class _BundleUpdateDialog extends ConsumerStatefulWidget {
  const _BundleUpdateDialog({required this.ticketId, this.closeParent});
  final String ticketId;
  final Future<bool> Function()? closeParent;

  @override
  ConsumerState<_BundleUpdateDialog> createState() =>
      _BundleUpdateDialogState();
}

const _bundleStatuses = [
  'open',
  'pending_customer',
  'pending_internal',
  'closed',
];

class _BundleUpdateDialogState extends ConsumerState<_BundleUpdateDialog> {
  final _body = TextEditingController();
  String? _answerId;
  Future<List<PreparedAnswer>>? _answers;

  Future<List<PreparedAnswer>> _loadAnswers() =>
      ref.read(apiProvider).helpdesk.listAnswers(active: true, kind: 'reply');

  String? get _replyAnswerId => _action == MassAction.reply ? _answerId : null;

  /// What the user picked; until then replying when allowed, else a note.
  MassAction? _chosen;
  MassAction get _action =>
      _chosen ?? (_canReply ? MassAction.reply : MassAction.note);
  bool get _canReply =>
      ref.read(meProvider).value?.permissions.contains('helpdesk.reply') ??
      false;
  String? _status;
  MassUpdateResult? _preview;
  MassUpdateResult? _done;

  /// Children left out of the update by the user after the preview.
  final _excluded = <String>{};
  String? _error;
  bool _busy = false;
  bool _parentClosed = false;
  bool get _closing => widget.closeParent != null;

  @override
  void initState() {
    super.initState();
    if (_closing) {
      _chosen = MassAction.status;
      _status = 'closed';
    }
    _body.addListener(() => setState(() {}));
  }

  @override
  void dispose() {
    _body.dispose();
    super.dispose();
  }

  bool get _canSubmit {
    if (_busy) return false;
    return switch (_action) {
      MassAction.status => _status != null,
      _ => _replyAnswerId != null || _body.text.trim().isNotEmpty,
    };
  }

  MassUpdateInput _input({required bool dryRun, List<String>? only}) =>
      MassUpdateInput(
        action: _action,
        body: _action == MassAction.status || _replyAnswerId != null
            ? null
            : _body.text,
        answerId: _replyAnswerId,
        previewTokens: dryRun || _replyAnswerId == null
            ? null
            : {
                for (final item in _preview!.items)
                  if (only!.contains(item.ticketId) &&
                      item.replyPreview != null)
                    item.ticketId: item.replyPreview!.token,
              },
        status: _status,
        dryRun: dryRun,
        childIds: only,
      );

  Future<void> _run({required bool dryRun, bool parentOnly = false}) async {
    if (_busy) return;
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      if (_closing && !dryRun) {
        final closed = await widget.closeParent!();
        if (!mounted) return;
        if (!closed || parentOnly) {
          Navigator.pop(context);
          return;
        }
        setState(() => _parentClosed = true);
      }
      final only = dryRun
          ? null
          : [
              for (final i in _preview!.items)
                if (i.outcome == MassOutcome.wouldApply &&
                    !_excluded.contains(i.ticketId))
                  i.ticketId,
            ];
      final result = await ref
          .read(apiProvider)
          .helpdesk
          .bundleUpdate(
            id: widget.ticketId,
            body: _input(dryRun: dryRun, only: only),
          );
      if (!mounted) return;
      setState(() {
        _busy = false;
        if (dryRun) {
          _preview = result;
          _excluded.clear();
        } else {
          _done = result;
        }
      });
    } catch (e) {
      if (mounted) {
        setState(() {
          _busy = false;
          _error = errorMessage(e);
        });
      }
    }
  }

  String _actionLabel(MassAction a) {
    final l = context.l10n;
    return switch (a) {
      MassAction.reply => l.bundleActionReply,
      MassAction.note => l.bundleActionNote,
      MassAction.status => l.bundleActionStatus,
      MassAction.$unknown => '',
    };
  }

  Widget _form(BuildContext context) {
    final l = context.l10n;
    final canReply =
        ref.watch(meProvider).value?.permissions.contains('helpdesk.reply') ??
        false;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      mainAxisSize: MainAxisSize.min,
      children: [
        Text(l.bundleUpdateHelp),
        const SizedBox(height: 12),
        SegmentedButton<MassAction>(
          key: const ValueKey('bundle-action'),
          segments: [
            ButtonSegment(
              value: MassAction.reply,
              enabled: canReply,
              icon: const Icon(AppIcons.mail),
              label: Text(_actionLabel(MassAction.reply)),
            ),
            ButtonSegment(
              value: MassAction.note,
              icon: const Icon(AppIcons.noteAlt),
              label: Text(_actionLabel(MassAction.note)),
            ),
            ButtonSegment(
              value: MassAction.status,
              icon: const Icon(AppIcons.sync),
              label: Text(_actionLabel(MassAction.status)),
            ),
          ],
          selected: {_action},
          onSelectionChanged: _busy
              ? null
              : (s) => setState(() => _chosen = s.first),
        ),
        const SizedBox(height: 12),
        if (_action == MassAction.reply) ...[
          _preparedAnswerField(l),
          const SizedBox(height: 8),
        ],
        if (_action != MassAction.status && _replyAnswerId == null)
          TextField(
            key: const ValueKey('bundle-body'),
            controller: _body,
            enabled: !_busy,
            minLines: 4,
            maxLines: 8,
            decoration: InputDecoration(
              labelText: _action == MassAction.reply
                  ? l.bundleActionReply
                  : l.bundleActionNote,
              alignLabelWithHint: true,
            ),
          ),
        if (_action != MassAction.status) const SizedBox(height: 8),
        DropdownButtonFormField<String?>(
          key: const ValueKey('bundle-status'),
          initialValue: _status,
          decoration: InputDecoration(
            labelText: _action == MassAction.status
                ? l.status
                : l.bundleStatusAfter,
          ),
          items: [
            if (_action != MassAction.status)
              DropdownMenuItem<String?>(
                value: null,
                child: Text(l.bundleStatusUnchanged),
              ),
            for (final s in _bundleStatuses)
              DropdownMenuItem<String?>(
                value: s,
                child: Text(l.ticketStatus(s)),
              ),
          ],
          onChanged: _busy ? null : (s) => setState(() => _status = s),
        ),
      ],
    );
  }

  Widget _preparedAnswerField(AppLocalizations l) =>
      FutureBuilder<List<PreparedAnswer>>(
        future: _answers ??= _loadAnswers(),
        builder: (context, snapshot) {
          if (snapshot.hasError) {
            return TextButton(
              onPressed: _busy
                  ? null
                  : () => setState(() => _answers = _loadAnswers()),
              child: Text('${l.preparedAnswers} · ${l.retry}'),
            );
          }
          return DropdownButtonFormField<String>(
            key: const ValueKey('bundle-answer'),
            initialValue: _answerId ?? '',
            isExpanded: true,
            decoration: InputDecoration(labelText: l.preparedAnswers),
            items: [
              DropdownMenuItem(value: '', child: Text(l.message)),
              for (final answer in snapshot.data ?? const <PreparedAnswer>[])
                DropdownMenuItem(
                  value: answer.id,
                  child: Text(answer.name, overflow: TextOverflow.ellipsis),
                ),
            ],
            onChanged: _busy || !snapshot.hasData
                ? null
                : (id) => setState(() => _answerId = id == '' ? null : id),
          );
        },
      );

  Widget _results(BuildContext context, MassUpdateResult r) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final preview = r.dryRun;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      mainAxisSize: MainAxisSize.min,
      children: [
        for (final i in r.items)
          ListTile(
            key: ValueKey('result-${i.ticketId}'),
            dense: true,
            contentPadding: EdgeInsets.zero,
            leading: preview && i.outcome == MassOutcome.wouldApply
                ? Checkbox(
                    value: !_excluded.contains(i.ticketId),
                    onChanged: _busy
                        ? null
                        : (v) => setState(() {
                            if (v ?? false) {
                              _excluded.remove(i.ticketId);
                            } else {
                              _excluded.add(i.ticketId);
                            }
                          }),
                  )
                : Icon(
                    switch (i.outcome) {
                      MassOutcome.applied => AppIcons.checkCircle,
                      MassOutcome.failed => AppIcons.error,
                      _ => AppIcons.removeCircle,
                    },
                    color: i.outcome == MassOutcome.failed
                        ? theme.colorScheme.error
                        : null,
                  ),
            title: Text(
              '${i.number} · ${i.subject}',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
            subtitle: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  [
                    switch (i.outcome) {
                      MassOutcome.wouldApply => l.bundleOutcomeWouldApply,
                      MassOutcome.applied => l.bundleOutcomeApplied,
                      MassOutcome.skipped => l.bundleOutcomeSkipped,
                      _ => l.bundleOutcomeFailed,
                    },
                    if (i.recipient != null) l.bundleRecipient(i.recipient!),
                    if (i.reason != null) i.reason!,
                  ].join(' · '),
                ),
                if (i.replyPreview case final reply?) ...[
                  const SizedBox(height: 6),
                  Text('${l.subject} · ${reply.language.toUpperCase()}'),
                  Text(reply.subject, style: theme.textTheme.titleSmall),
                  SelectableText(reply.body),
                ],
              ],
            ),
          ),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final done = _done;
    final preview = _preview;
    final selected = preview == null
        ? 0
        : preview.items
              .where(
                (i) =>
                    i.outcome == MassOutcome.wouldApply &&
                    !_excluded.contains(i.ticketId),
              )
              .length;
    final dialog = AlertDialog(
      key: const ValueKey('bundle-update-dialog'),
      title: Text(_closing ? l.bundleCloseTitle : l.bundleUpdateTitle),
      content: SizedBox(
        width: 560,
        child: SingleChildScrollView(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            mainAxisSize: MainAxisSize.min,
            children: [
              if (_parentClosed) Text(l.bundleParentClosed),
              if (done != null) ...[
                Text(l.bundleDone(done.updated)),
                const SizedBox(height: 8),
                _results(context, done),
              ] else if (preview != null && !_parentClosed) ...[
                _results(context, preview),
              ] else if (_closing && !_parentClosed)
                Text(l.bundleCloseHelp)
              else if (!_closing)
                _form(context),
              if (_error != null)
                Padding(
                  padding: const EdgeInsets.only(top: 8),
                  child: Text(
                    _error!,
                    style: TextStyle(
                      color: Theme.of(context).colorScheme.error,
                    ),
                  ),
                ),
            ],
          ),
        ),
      ),
      actions: [
        if (done != null || (_parentClosed && !_busy))
          FilledButton(
            onPressed: () => Navigator.pop(context),
            child: Text(l.close),
          )
        else ...[
          TextButton(
            onPressed: _busy ? null : () => Navigator.pop(context),
            child: Text(l.cancel),
          ),
          if (_closing)
            TextButton(
              key: const ValueKey('bundle-close-parent-only'),
              onPressed: _busy
                  ? null
                  : () => _run(dryRun: false, parentOnly: true),
              child: Text(l.bundleCloseParentOnly),
            ),
          if (preview != null) ...[
            if (!_closing)
              TextButton(
                key: const ValueKey('bundle-edit'),
                onPressed: _busy ? null : () => setState(() => _preview = null),
                child: Text(l.bundleEdit),
              ),
            FilledButton(
              key: const ValueKey('bundle-apply'),
              onPressed: _busy || selected == 0
                  ? null
                  : () => _run(dryRun: false),
              child: Text(
                _closing ? l.bundleCloseSelected : l.bundleApply(selected),
              ),
            ),
          ] else
            FilledButton(
              key: const ValueKey('bundle-preview'),
              onPressed: _canSubmit ? () => _run(dryRun: true) : null,
              child: Text(l.bundlePreview),
            ),
        ],
      ],
    );
    return _closing ? PopScope(canPop: !_busy, child: dialog) : dialog;
  }
}
