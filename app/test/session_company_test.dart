import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/app/session.dart';
import 'package:tradocraft_app/features/field/offline/kv_store.dart';

import 'fake_http.dart';

void main() {
  const signedIn = Session(serverUrl: 'http://x', devUser: 'a@example.com');

  ProviderContainer container(Session s, MemoryKvStore store) {
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['x']),
    });
    final c = ProviderContainer(
      overrides: [
        initialSessionProvider.overrideWithValue(s),
        kvStoreProvider.overrideWithValue(store),
        dioProvider.overrideWithValue(fakeDio(http)),
      ],
    );
    addTearDown(c.dispose);
    return c;
  }

  test('the company /me reports is pinned and sent as X-Company-Id', () async {
    final store = MemoryKvStore();
    final c = container(signedIn, store);
    await c.read(meProvider.future);
    await Future<void>.delayed(Duration.zero);
    final s = c.read(sessionProvider);
    expect(s.companyId, 'co');
    expect(s.headers['X-Company-Id'], 'co');
    expect(store.data['company_id'], 'co');
  });

  test('an explicit company is kept', () async {
    final c = container(
      const Session(
        serverUrl: 'http://x',
        devUser: 'a@example.com',
        companyId: 'other',
      ),
      MemoryKvStore(),
    );
    await c.read(meProvider.future);
    await Future<void>.delayed(Duration.zero);
    expect(c.read(sessionProvider).companyId, 'other');
  });

  test('a signed-out session is not pinned', () async {
    final c = container(Session.signedOut, MemoryKvStore());
    await c.read(sessionProvider.notifier).pinCompany('co');
    expect(c.read(sessionProvider).companyId, isNull);
  });
}
