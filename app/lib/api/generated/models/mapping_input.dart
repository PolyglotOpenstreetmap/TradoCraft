// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'column_pair.dart';
import 'match_on.dart';

part 'mapping_input.g.dart';

@JsonSerializable()
class MappingInput {
  const MappingInput({
    required this.columns,
    required this.entity,
    required this.name,
    this.matchOn,
  });
  
  factory MappingInput.fromJson(Map<String, Object?> json) => _$MappingInputFromJson(json);
  
  final List<ColumnPair> columns;
  final String entity;

  /// How a run with this mapping matches rows; `key` when absent (ADR 0103).
  @JsonKey(includeIfNull: false,name: 'match_on')
  final MatchOn? matchOn;

  /// Saving under an existing name replaces that mapping.
  final String name;

  Map<String, Object?> toJson() => _$MappingInputToJson(this);
}
