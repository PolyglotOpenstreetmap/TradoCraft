import 'dart:typed_data';

import 'package:dio/dio.dart';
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

  test(
    'a client taken before /me answered sends the company pinned later',
    () async {
      final sent = <String, Object?>{};
      final adapter = _Recording(sent);
      Dio dio(Session s, Session Function() now) =>
          Dio(BaseOptions(baseUrl: s.serverUrl, headers: s.headers))
            ..httpClientAdapter = adapter
            ..interceptors.add(CompanyPinInterceptor(s, now));
      var current = signedIn;
      // A screen keeps this client while /me is still loading.
      final kept = dio(signedIn, () => current);
      // /me answers later and the session is pinned.
      current = const Session(
        serverUrl: 'http://x',
        devUser: 'a@example.com',
        companyId: 'co',
      );
      await kept.post<void>('/api/v1/todos');
      expect(sent['X-Company-Id'], 'co');
    },
  );

  test('a client of an earlier sign-in never takes a later company', () async {
    final sent = <String, Object?>{};
    final kept =
        Dio(BaseOptions(baseUrl: 'http://x', headers: signedIn.headers))
          ..httpClientAdapter = _Recording(sent)
          ..interceptors.add(
            CompanyPinInterceptor(
              signedIn,
              () => const Session(
                serverUrl: 'http://x',
                devUser: 'b@example.com',
                companyId: 'co',
              ),
            ),
          );
    await kept.post<void>('/api/v1/todos');
    expect(sent.containsKey('X-Company-Id'), isFalse);
  });
}

/// Records the headers of the last request and answers 204.
class _Recording implements HttpClientAdapter {
  _Recording(this.sent);

  final Map<String, Object?> sent;

  @override
  Future<ResponseBody> fetch(
    RequestOptions o,
    Stream<Uint8List>? body,
    Future<void>? cancel,
  ) async {
    sent
      ..clear()
      ..addAll(o.headers);
    return ResponseBody.fromString('', 204);
  }

  @override
  void close({bool force = false}) {}
}
