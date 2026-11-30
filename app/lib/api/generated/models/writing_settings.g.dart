// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'writing_settings.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

WritingSettings _$WritingSettingsFromJson(Map<String, dynamic> json) =>
    WritingSettings(
      proofreading: json['proofreading'] as bool,
      tools: (json['tools'] as List<dynamic>)
          .map((e) => WritingTool.fromJson(e as Map<String, dynamic>))
          .toList(),
    );

Map<String, dynamic> _$WritingSettingsToJson(WritingSettings instance) =>
    <String, dynamic>{
      'proofreading': instance.proofreading,
      'tools': instance.tools,
    };
