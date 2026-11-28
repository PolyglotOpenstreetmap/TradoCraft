// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'external_ref.g.dart';

/// One stored reference.
@JsonSerializable()
class ExternalRef {
  const ExternalRef({
    required this.createdAt,
    required this.entity,
    required this.externalId,
    required this.id,
    required this.recordId,
    required this.source,
  });
  
  factory ExternalRef.fromJson(Map<String, Object?> json) => _$ExternalRefFromJson(json);
  
  @JsonKey(name: 'created_at')
  final DateTime createdAt;

  /// The key of the entity (`products`, `customers`).
  final String entity;

  /// The id the record had there.
  @JsonKey(name: 'external_id')
  final String externalId;
  final String id;
  @JsonKey(name: 'record_id')
  final String recordId;

  /// The label of the other system.
  final String source;

  Map<String, Object?> toJson() => _$ExternalRefToJson(this);
}
