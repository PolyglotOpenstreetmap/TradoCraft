import 'package:flutter_test/flutter_test.dart';
import 'package:tradocraft_app/app/return_to.dart';

void main() {
  group('safeNext', () {
    test('accepts in-app locations with a query', () {
      const p = '/helpdesk/incoming-call?phoneNumber=%2B32478000044';
      expect(safeNext(p), p);
      expect(safeNext('/quotations'), '/quotations');
    });

    test('rejects anything that could leave the app', () {
      for (final bad in [
        null,
        '',
        'https://evil.example/',
        '//evil.example/path',
        r'/\evil.example',
        'javascript:alert(1)',
        'helpdesk/incoming-call',
        '/home\n/x',
      ]) {
        expect(safeNext(bad), isNull, reason: '$bad');
      }
    });

    test('rejects the sign-in and setup pages (no redirect loop)', () {
      for (final bad in ['/login', '/login?next=/home', '/setup', '/login/']) {
        expect(safeNext(bad), isNull, reason: bad);
      }
    });
  });

  group('loginLocationReturningTo', () {
    test('keeps the target, number included', () {
      final login = loginLocationReturningTo(
        incomingCallLocation('+32 478 00 00 44'),
      );
      final uri = Uri.parse(login);
      expect(uri.path, '/login');
      final next = uri.queryParameters['next'];
      expect(next, '/helpdesk/incoming-call?phoneNumber=%2B32+478+00+00+44');
      // Round trip: the number comes back intact, plus sign included.
      expect(
        Uri.parse(next!).queryParameters['phoneNumber'],
        '+32 478 00 00 44',
      );
    });

    test('the default landing page needs no target', () {
      expect(loginLocationReturningTo(defaultLocation), '/login');
    });

    test('an unsafe target is dropped', () {
      expect(loginLocationReturningTo('//evil.example'), '/login');
    });
  });
}
