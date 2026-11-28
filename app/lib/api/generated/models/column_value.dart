// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'column_value.g.dart';

/// One distinct value of a file column.
@JsonSerializable()
class ColumnValue {
  const ColumnValue({
    required this.rows,
    required this.value,
    this.label,
  });
  
  factory ColumnValue.fromJson(Map<String, Object?> json) => _$ColumnValueFromJson(json);
  
  /// The first non-empty label cell on a row with this value; null without a label column or.
  /// when every such cell is empty.
  @JsonKey(includeIfNull: false)
  final String? label;

  /// Rows with this value.
  final int rows;

  /// The cell as text, trimmed.
  final String value;

  Map<String, Object?> toJson() => _$ColumnValueToJson(this);
}
