// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'proofreading_match.dart';

part 'proofreading_result.g.dart';

@JsonSerializable()
class ProofreadingResult {
  const ProofreadingResult({
    required this.matches,
  });
  
  factory ProofreadingResult.fromJson(Map<String, Object?> json) => _$ProofreadingResultFromJson(json);
  
  final List<ProofreadingMatch> matches;

  Map<String, Object?> toJson() => _$ProofreadingResultToJson(this);
}
