// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'bundle_reply_preview.g.dart';

@JsonSerializable()
class BundleReplyPreview {
  const BundleReplyPreview({
    required this.body,
    required this.fallback,
    required this.language,
    required this.subject,
    required this.token,
  });
  
  factory BundleReplyPreview.fromJson(Map<String, Object?> json) => _$BundleReplyPreviewFromJson(json);
  
  final String body;
  final bool fallback;
  final String language;
  final String subject;
  final String token;

  Map<String, Object?> toJson() => _$BundleReplyPreviewToJson(this);
}
