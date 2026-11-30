// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'proofreading_result.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ProofreadingResult _$ProofreadingResultFromJson(Map<String, dynamic> json) =>
    ProofreadingResult(
      matches: (json['matches'] as List<dynamic>)
          .map((e) => ProofreadingMatch.fromJson(e as Map<String, dynamic>))
          .toList(),
    );

Map<String, dynamic> _$ProofreadingResultToJson(ProofreadingResult instance) =>
    <String, dynamic>{'matches': instance.matches};
