// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'proofreading_match.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ProofreadingMatch _$ProofreadingMatchFromJson(Map<String, dynamic> json) =>
    ProofreadingMatch(
      length: (json['length'] as num).toInt(),
      message: json['message'] as String,
      offset: (json['offset'] as num).toInt(),
      replacements: (json['replacements'] as List<dynamic>)
          .map((e) => Replacement.fromJson(e as Map<String, dynamic>))
          .toList(),
    );

Map<String, dynamic> _$ProofreadingMatchToJson(ProofreadingMatch instance) =>
    <String, dynamic>{
      'length': instance.length,
      'message': instance.message,
      'offset': instance.offset,
      'replacements': instance.replacements,
    };
