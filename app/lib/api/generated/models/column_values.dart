// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'column_value.dart';

part 'column_values.g.dart';

/// Distinct values or value-label pairs, in order of first appearance.
@JsonSerializable()
class ColumnValues {
  const ColumnValues({
    required this.truncated,
    required this.values,
  });
  
  factory ColumnValues.fromJson(Map<String, Object?> json) => _$ColumnValuesFromJson(json);
  
  /// More than 500 distinct entries: only the first 500 are listed.
  final bool truncated;
  final List<ColumnValue> values;

  Map<String, Object?> toJson() => _$ColumnValuesToJson(this);
}
