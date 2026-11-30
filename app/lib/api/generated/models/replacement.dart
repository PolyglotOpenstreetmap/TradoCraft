// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'replacement.g.dart';

@JsonSerializable()
class Replacement {
  const Replacement({
    required this.value,
  });
  
  factory Replacement.fromJson(Map<String, Object?> json) => _$ReplacementFromJson(json);
  
  final String value;

  Map<String, Object?> toJson() => _$ReplacementToJson(this);
}
