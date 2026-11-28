// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'filter_op.dart';

part 'row_filter.g.dart';

/// A condition on a file column: a row for which it holds is skipped. Cells are compared as text,.
/// trimmed and case-insensitively; when both sides read as a boolean (`true`/`1`/`yes`,.
/// `false`/`0`/`no`) they are compared as booleans.
@JsonSerializable()
class RowFilter {
  const RowFilter({
    required this.column,
    required this.op,
    this.value,
  });
  
  factory RowFilter.fromJson(Map<String, Object?> json) => _$RowFilterFromJson(json);
  
  /// The column as the file names it (compared trimmed and case-insensitively).
  final String column;
  final FilterOp op;

  /// The value to compare with: required for `equals` and `not_equals`, absent otherwise.
  @JsonKey(includeIfNull: false)
  final String? value;

  Map<String, Object?> toJson() => _$RowFilterToJson(this);
}
