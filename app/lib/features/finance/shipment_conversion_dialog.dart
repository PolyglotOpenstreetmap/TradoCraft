import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';

/// Records the verified conversion of an order line that shipped before conversions were frozen
/// at shipment: the whole ordered quantity in the stock unit it shipped in, with a note on how it
/// was verified. Pops `true` once recorded.
class ShipmentConversionDialog extends ConsumerStatefulWidget {
  const ShipmentConversionDialog({super.key, required this.line});

  /// A shipped delivery line of the order line, in the stock unit.
  final DeliveryNoteLine line;

  @override
  ConsumerState<ShipmentConversionDialog> createState() =>
      _ShipmentConversionDialogState();
}

class _ShipmentConversionDialogState
    extends ConsumerState<ShipmentConversionDialog> {
  final _quantity = TextEditingController();
  final _note = TextEditingController();
  bool _busy = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    _quantity.addListener(_changed);
    _note.addListener(_changed);
  }

  @override
  void dispose() {
    _quantity.dispose();
    _note.dispose();
    super.dispose();
  }

  void _changed() => setState(() {});

  String get _orderedStock => _quantity.text.trim().replaceAll(',', '.');

  bool get _valid =>
      (double.tryParse(_orderedStock) ?? 0) > 0 && _note.text.trim().isNotEmpty;

  Future<void> _save() async {
    final navigator = Navigator.of(context);
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await ref
          .read(apiProvider)
          .delivery
          .recordShipmentConversion(
            id: widget.line.orderLineId,
            body: ShipmentConversionInput(
              stockUnit: widget.line.unit,
              orderedStockQuantity: _orderedStock,
              note: _note.text.trim(),
            ),
          );
      if (mounted) navigator.pop(true);
    } catch (error) {
      if (mounted) setState(() => _error = errorMessage(error));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final line = widget.line;
    return PopScope(
      canPop: !_busy,
      child: AlertDialog(
        title: Text(l.cbRecordConversion),
        content: SizedBox(
          width: 480,
          child: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  l.cbConversionIntro(
                    line.productName,
                    line.orderQuantity,
                    line.orderUnit,
                    line.quantity,
                    line.unit,
                  ),
                ),
                TextFormField(
                  key: const ValueKey('conversion-unit'),
                  initialValue: line.unit,
                  readOnly: true,
                  enabled: false,
                  decoration: InputDecoration(labelText: l.cbStockUnit),
                ),
                TextField(
                  key: const ValueKey('conversion-quantity'),
                  controller: _quantity,
                  enabled: !_busy,
                  decoration: InputDecoration(
                    labelText: '${l.cbOrderedStockQuantity} (${line.unit})',
                  ),
                  keyboardType: const TextInputType.numberWithOptions(
                    decimal: true,
                  ),
                ),
                TextField(
                  key: const ValueKey('conversion-note'),
                  controller: _note,
                  enabled: !_busy,
                  minLines: 2,
                  maxLines: 4,
                  decoration: InputDecoration(labelText: l.cbConversionNote),
                ),
                if (_error != null) Text(_error!),
                if (_busy) const LinearProgressIndicator(),
              ],
            ),
          ),
        ),
        actions: [
          TextButton(
            onPressed: _busy ? null : () => Navigator.of(context).pop(false),
            child: Text(MaterialLocalizations.of(context).cancelButtonLabel),
          ),
          FilledButton(
            key: const ValueKey('conversion-save'),
            onPressed: _busy || !_valid ? null : _save,
            child: Text(l.cbRecordConversion),
          ),
        ],
      ),
    );
  }
}
