import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/finance/shipment_conversion_dialog.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

const _path = 'PUT /api/v1/delivery/order-lines/ol1/shipment-conversion';

final _line = DeliveryNoteLine.fromJson({
  'id': 'l1',
  'position': 1,
  'order_line_id': 'ol1',
  'order_position': 1,
  'product_id': 'p1',
  'product_code': 'FRAME',
  'product_name': 'Frame',
  'tracking': 'none',
  'quantity': '10',
  'unit': 'pcs',
  'location_id': 'loc1',
  'location': 'WH1/MAIN',
  'lot_id': null,
  'lot_number': null,
  'serial_unit_id': null,
  'serial_number': null,
  'stock_move_id': 'm1',
  'order_quantity': '1',
  'order_unit': 'box',
  'shipment_conversion_verified': false,
});

/// Opens the dialog from a button and records what it popped.
Future<List<bool?>> _open(WidgetTester tester, FakeHttp http) async {
  final results = <bool?>[];
  await tester.pumpWidget(
    ProviderScope(
      overrides: [dioProvider.overrideWithValue(fakeDio(http))],
      child: MaterialApp(
        locale: const Locale('en'),
        localizationsDelegates: [
          AppLocalizations.delegate,
          ...GlobalMaterialLocalizations.delegates,
        ],
        supportedLocales: AppLocalizations.supportedLocales,
        home: Scaffold(
          body: Builder(
            builder: (context) => TextButton(
              onPressed: () async => results.add(
                await showDialog<bool>(
                  context: context,
                  builder: (_) => ShipmentConversionDialog(line: _line),
                ),
              ),
              child: const Text('open'),
            ),
          ),
        ),
      ),
    ),
  );
  await tester.tap(find.text('open'));
  await tester.pumpAndSettle();
  return results;
}

FilledButton _save(WidgetTester tester) =>
    tester.widget(find.byKey(const ValueKey('conversion-save')));

void main() {
  testWidgets('records the ordered quantity in the shipped stock unit', (
    tester,
  ) async {
    final http = FakeHttp({
      _path: (_) => {
        'order_line_id': 'ol1',
        'stock_unit': 'pcs',
        'ordered_stock_quantity': '10',
        'shipped_stock_quantity': '10',
      },
    });
    final results = await _open(tester, http);
    expect(
      find.textContaining('ordered 1 box, shipped 10 pcs'),
      findsOneWidget,
    );
    final unit = tester.widget<TextField>(
      find.descendant(
        of: find.byKey(const ValueKey('conversion-unit')),
        matching: find.byType(TextField),
      ),
    );
    expect(unit.controller!.text, 'pcs');
    expect(unit.readOnly, isTrue);

    // Both the quantity and the note are required.
    expect(_save(tester).onPressed, isNull);
    await tester.enterText(
      find.byKey(const ValueKey('conversion-quantity')),
      '10',
    );
    await tester.pump();
    expect(_save(tester).onPressed, isNull);
    await tester.enterText(
      find.byKey(const ValueKey('conversion-note')),
      ' Packing slip PS-17 ',
    );
    await tester.pump();
    expect(_save(tester).onPressed, isNotNull);

    await tester.tap(find.byKey(const ValueKey('conversion-save')));
    await tester.pumpAndSettle();
    expect(http.bodies[_path], {
      'stock_unit': 'pcs',
      'ordered_stock_quantity': '10',
      'note': 'Packing slip PS-17',
    });
    expect(results, [true]);
    expect(find.byType(ShipmentConversionDialog), findsNothing);
  });

  testWidgets('shows a refusal and stays open', (tester) async {
    final http = FakeHttp({
      _path: (_) => const FakeStatus(409, {
        'error': 'conflict',
        'code': 'shipment_conversion_already_set',
        'message': 'the shipment conversion is already recorded',
      }),
    });
    final results = await _open(tester, http);
    await tester.enterText(
      find.byKey(const ValueKey('conversion-quantity')),
      '10',
    );
    await tester.enterText(
      find.byKey(const ValueKey('conversion-note')),
      'Packing slip',
    );
    await tester.pump();
    await tester.tap(find.byKey(const ValueKey('conversion-save')));
    await tester.pumpAndSettle();
    expect(
      find.text('the shipment conversion is already recorded'),
      findsOneWidget,
    );
    expect(find.byType(ShipmentConversionDialog), findsOneWidget);
    expect(results, isEmpty);
  });
}
