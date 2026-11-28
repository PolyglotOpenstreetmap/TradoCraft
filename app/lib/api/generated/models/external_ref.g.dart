// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'external_ref.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ExternalRef _$ExternalRefFromJson(Map<String, dynamic> json) => ExternalRef(
  createdAt: DateTime.parse(json['created_at'] as String),
  entity: json['entity'] as String,
  externalId: json['external_id'] as String,
  id: json['id'] as String,
  recordId: json['record_id'] as String,
  source: json['source'] as String,
);

Map<String, dynamic> _$ExternalRefToJson(ExternalRef instance) =>
    <String, dynamic>{
      'created_at': instance.createdAt.toIso8601String(),
      'entity': instance.entity,
      'external_id': instance.externalId,
      'id': instance.id,
      'record_id': instance.recordId,
      'source': instance.source,
    };
