// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'editor_draft.g.dart';

@JsonSerializable()
class EditorDraft {
  const EditorDraft({
    required this.content,
    required this.recordVersion,
    required this.revision,
  });
  
  factory EditorDraft.fromJson(Map<String, Object?> json) => _$EditorDraftFromJson(json);
  
  final dynamic content;
  @JsonKey(name: 'record_version')
  final String recordVersion;
  final String revision;

  Map<String, Object?> toJson() => _$EditorDraftToJson(this);
}
