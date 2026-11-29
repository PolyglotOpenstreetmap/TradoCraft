// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'save_editor_draft.g.dart';

@JsonSerializable()
class SaveEditorDraft {
  const SaveEditorDraft({
    required this.content,
    required this.recordVersion,
    required this.revision,
    this.expectedRevision,
  });
  
  factory SaveEditorDraft.fromJson(Map<String, Object?> json) => _$SaveEditorDraftFromJson(json);
  
  final dynamic content;
  @JsonKey(includeIfNull: false,name: 'expected_revision')
  final String? expectedRevision;
  @JsonKey(name: 'record_version')
  final String recordVersion;
  final String revision;

  Map<String, Object?> toJson() => _$SaveEditorDraftToJson(this);
}
