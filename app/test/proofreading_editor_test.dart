import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/helpdesk/proofreading_editor.dart';

import 'fake_http.dart';

void main() {
  testWidgets('live proofreading marks and replaces the current draft', (
    tester,
  ) async {
    final http = FakeHttp({
      'GET /api/v1/helpdesk/writing-settings': (_) => {
        'proofreading': true,
        'tools': [],
      },
      'POST /api/v1/helpdesk/proofreading': (body) => {
        'matches': (body as Map)['text'] == '🛠 Il es parti.'
            ? [
                {
                  'message': 'Conjugaison erronée.',
                  'offset': 6,
                  'length': 2,
                  'replacements': [
                    {'value': 'est'},
                  ],
                },
              ]
            : [],
      },
    });
    final controller = ProofreadingController();
    addTearDown(controller.dispose);
    await tester.pumpWidget(
      ProviderScope(
        overrides: [dioProvider.overrideWithValue(fakeDio(http))],
        child: MaterialApp(
          home: Scaffold(
            body: ProofreadingEditor(
              controller: controller,
              language: 'fr',
              decoration: const InputDecoration(labelText: 'Reply'),
            ),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField), '🛠 Il es parti.');
    await tester.pump(const Duration(milliseconds: 749));
    expect(
      http.requests,
      isNot(contains('POST /api/v1/helpdesk/proofreading')),
    );
    await tester.pump(const Duration(milliseconds: 1));
    await tester.pumpAndSettle();

    final editor = tester.element(find.byType(EditableText));
    final spans = controller.buildTextSpan(
      context: editor,
      withComposing: false,
    );
    expect(
      spans.children!
          .whereType<TextSpan>()
          .singleWhere((span) => span.text == 'es')
          .style!
          .decorationStyle,
      TextDecorationStyle.wavy,
    );
    await tester.tap(find.widgetWithText(TextButton, 'est'));
    await tester.pumpAndSettle();
    expect(controller.text, '🛠 Il est parti.');
    expect(controller.matches, isEmpty);
  });
}
