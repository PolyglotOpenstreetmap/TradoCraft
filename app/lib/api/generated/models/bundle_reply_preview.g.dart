// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'bundle_reply_preview.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BundleReplyPreview _$BundleReplyPreviewFromJson(Map<String, dynamic> json) =>
    BundleReplyPreview(
      body: json['body'] as String,
      fallback: json['fallback'] as bool,
      language: json['language'] as String,
      subject: json['subject'] as String,
      token: json['token'] as String,
    );

Map<String, dynamic> _$BundleReplyPreviewToJson(BundleReplyPreview instance) =>
    <String, dynamic>{
      'body': instance.body,
      'fallback': instance.fallback,
      'language': instance.language,
      'subject': instance.subject,
      'token': instance.token,
    };
