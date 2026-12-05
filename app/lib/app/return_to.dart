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

/// The caller's number from the `phoneNumber` query value.
///
/// A phone system may put the number into the link unencoded (`?phoneNumber=+32478000044`). A
/// query string reads a literal `+` as a space, so the leading `+` of an international number
/// arrives as a space. A phone number never starts with a space, so a leading space before a digit
/// 1-9 is that `+` (a country code never starts with 0), and is put back. Without it the server
/// cannot tell `+32...` from a national number.
String callerNumber(String? raw) {
  final value = raw ?? '';
  final trimmed = value.trim();
  if (value.startsWith(' ') && RegExp(r'^[1-9]').hasMatch(trimmed)) {
    return '+$trimmed';
  }
  return trimmed;
}
