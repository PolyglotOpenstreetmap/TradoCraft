/// Where to send the user after signing in.
///
/// The target travels in the address (`/login?next=<location>`), not in storage, so it survives a
/// different browser or profile and leaves nothing behind. Only in-app locations are accepted:
/// anything that could leave the app (another origin, a scheme, a protocol-relative `//host`) is
/// dropped.
library;

/// The location people land on without a target; it needs no `next`.
const defaultLocation = '/quotations';

/// [raw] when it is a safe in-app location (a path with an optional query), else null.
String? safeNext(String? raw) {
  final next = raw?.trim();
  if (next == null || !next.startsWith('/') || next.startsWith('//')) {
    return null;
  }
  if (next.contains('\\') || next.runes.any((r) => r < 0x20 || r == 0x7f)) {
    return null;
  }
  final path = next.split(RegExp('[?#]')).first;
  final bare = path.length > 1 && path.endsWith('/')
      ? path.substring(0, path.length - 1)
      : path;
  if (bare == '/login' || bare == '/setup') return null;
  return next;
}

/// The sign-in location that returns to [location] afterwards.
String loginLocationReturningTo(String location) {
  if (location == defaultLocation || safeNext(location) == null) {
    return '/login';
  }
  return '/login?next=${Uri.encodeQueryComponent(location)}';
}

/// The incoming-call location for [phone], with the number encoded so a leading `+` survives.
String incomingCallLocation(String phone) =>
    '/helpdesk/incoming-call?phoneNumber=${Uri.encodeQueryComponent(phone)}';
