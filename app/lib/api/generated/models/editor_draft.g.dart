// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'editor_draft.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

EditorDraft _$EditorDraftFromJson(Map<String, dynamic> json) => EditorDraft(
  content: json['content'],
  recordVersion: json['record_version'] as String,
  revision: json['revision'] as String,
);

Map<String, dynamic> _$EditorDraftToJson(EditorDraft instance) =>
    <String, dynamic>{
      'content': instance.content,
      'record_version': instance.recordVersion,
      'revision': instance.revision,
    };
