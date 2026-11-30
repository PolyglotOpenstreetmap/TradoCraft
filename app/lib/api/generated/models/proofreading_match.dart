// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'replacement.dart';

part 'proofreading_match.g.dart';

@JsonSerializable()
class ProofreadingMatch {
  const ProofreadingMatch({
    required this.length,
    required this.message,
    required this.offset,
    required this.replacements,
  });
  
  factory ProofreadingMatch.fromJson(Map<String, Object?> json) => _$ProofreadingMatchFromJson(json);
  
  final int length;
  final String message;
  final int offset;
  final List<Replacement> replacements;

  Map<String, Object?> toJson() => _$ProofreadingMatchToJson(this);
}
