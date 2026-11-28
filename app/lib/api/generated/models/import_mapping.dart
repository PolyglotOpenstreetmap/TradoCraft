// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'column_pair.dart';
import 'on_duplicate.dart';
import 'row_filter.dart';

part 'import_mapping.g.dart';

/// A saved column mapping.
@JsonSerializable()
class ImportMapping {
  const ImportMapping({
    required this.columns,
    required this.createdAt,
    required this.entity,
    required this.id,
    required this.name,
    required this.updatedAt,
    this.filters,
    this.onDuplicate,
  });
  
  factory ImportMapping.fromJson(Map<String, Object?> json) => _$ImportMappingFromJson(json);
  
  final List<ColumnPair> columns;
  @JsonKey(name: 'created_at')
  final DateTime createdAt;
  final String entity;

  /// Conditions that skip a row of the file (absent from older servers: none).
  @JsonKey(includeIfNull: false)
  final List<RowFilter>? filters;
  final String id;
  final String name;

  /// What to do with rows that have the same key (absent from older servers: `error`).
  @JsonKey(includeIfNull: false,name: 'on_duplicate')
  final OnDuplicate? onDuplicate;
  @JsonKey(name: 'updated_at')
  final DateTime updatedAt;

  Map<String, Object?> toJson() => _$ImportMappingToJson(this);
}
