// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'proofreading_input.g.dart';

@JsonSerializable()
class ProofreadingInput {
  const ProofreadingInput({
    required this.language,
    required this.text,
  });
  
  factory ProofreadingInput.fromJson(Map<String, Object?> json) => _$ProofreadingInputFromJson(json);
  
  final String language;
  final String text;

  Map<String, Object?> toJson() => _$ProofreadingInputToJson(this);
}
