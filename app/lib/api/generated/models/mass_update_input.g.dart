// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'mass_update_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

MassUpdateInput _$MassUpdateInputFromJson(Map<String, dynamic> json) =>
    MassUpdateInput(
      action: MassAction.fromJson(json['action'] as String),
      answerId: json['answer_id'] as String?,
      body: json['body'] as String?,
      childIds: (json['child_ids'] as List<dynamic>?)
          ?.map((e) => e as String)
          .toList(),
      dryRun: json['dry_run'] as bool?,
      previewTokens: (json['preview_tokens'] as Map<String, dynamic>?)?.map(
        (k, e) => MapEntry(k, e as String),
      ),
      status: json['status'] as String?,
      subject: json['subject'] as String?,
    );

Map<String, dynamic> _$MassUpdateInputToJson(MassUpdateInput instance) =>
    <String, dynamic>{
      'action': instance.action,
      'answer_id': ?instance.answerId,
      'body': ?instance.body,
      'child_ids': ?instance.childIds,
      'dry_run': ?instance.dryRun,
      'preview_tokens': ?instance.previewTokens,
      'status': ?instance.status,
      'subject': ?instance.subject,
    };
