// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'column_value.g.dart';

/// One distinct value or value-label pair.
@JsonSerializable()
class ColumnValue {
  const ColumnValue({
    required this.rows,
    required this.value,
    this.label,
  });
  
  factory ColumnValue.fromJson(Map<String, Object?> json) => _$ColumnValueFromJson(json);
  
  /// The paired label in grouped mode, otherwise the first non-empty label for this value.
  /// Null when the applicable label is empty or when no label column was requested.
  @JsonKey(includeIfNull: false)
  final String? label;

  /// Rows represented by this entry.
  final int rows;

  /// The cell as text, trimmed.
  final String value;

  Map<String, Object?> toJson() => _$ColumnValueToJson(this);
}
