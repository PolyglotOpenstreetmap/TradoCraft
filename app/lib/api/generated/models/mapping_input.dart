// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'column_pair.dart';
import 'on_duplicate.dart';
import 'row_filter.dart';

part 'mapping_input.g.dart';

@JsonSerializable()
class MappingInput {
  const MappingInput({
    required this.columns,
    required this.entity,
    required this.name,
    this.filters,
    this.onDuplicate,
  });
  
  factory MappingInput.fromJson(Map<String, Object?> json) => _$MappingInputFromJson(json);
  
  final List<ColumnPair> columns;
  final String entity;

  /// Conditions that skip a row of the file; none when absent.
  @JsonKey(includeIfNull: false)
  final List<RowFilter>? filters;

  /// Saving under an existing name replaces that mapping.
  final String name;

  /// What to do with rows that have the same key; `error` when absent.
  @JsonKey(includeIfNull: false,name: 'on_duplicate')
  final OnDuplicate? onDuplicate;

  Map<String, Object?> toJson() => _$MappingInputToJson(this);
}
