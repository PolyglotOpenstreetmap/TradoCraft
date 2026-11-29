// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'save_editor_draft.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SaveEditorDraft _$SaveEditorDraftFromJson(Map<String, dynamic> json) =>
    SaveEditorDraft(
      content: json['content'],
      recordVersion: json['record_version'] as String,
      revision: json['revision'] as String,
      expectedRevision: json['expected_revision'] as String?,
    );

Map<String, dynamic> _$SaveEditorDraftToJson(SaveEditorDraft instance) =>
    <String, dynamic>{
      'content': instance.content,
      'expected_revision': ?instance.expectedRevision,
      'record_version': instance.recordVersion,
      'revision': instance.revision,
    };
