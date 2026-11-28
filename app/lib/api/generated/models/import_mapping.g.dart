// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'import_mapping.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ImportMapping _$ImportMappingFromJson(Map<String, dynamic> json) =>
    ImportMapping(
      columns: (json['columns'] as List<dynamic>)
          .map((e) => ColumnPair.fromJson(e as Map<String, dynamic>))
          .toList(),
      createdAt: DateTime.parse(json['created_at'] as String),
      entity: json['entity'] as String,
      id: json['id'] as String,
      name: json['name'] as String,
      updatedAt: DateTime.parse(json['updated_at'] as String),
      filters: (json['filters'] as List<dynamic>?)
          ?.map((e) => RowFilter.fromJson(e as Map<String, dynamic>))
          .toList(),
      matchOn: json['match_on'] == null
          ? null
          : MatchOn.fromJson(json['match_on'] as String),
      onDuplicate: json['on_duplicate'] == null
          ? null
          : OnDuplicate.fromJson(json['on_duplicate'] as String),
    );

Map<String, dynamic> _$ImportMappingToJson(ImportMapping instance) =>
    <String, dynamic>{
      'columns': instance.columns,
      'created_at': instance.createdAt.toIso8601String(),
      'entity': instance.entity,
      'filters': ?instance.filters,
      'id': instance.id,
      'match_on': ?instance.matchOn,
      'name': instance.name,
      'on_duplicate': ?instance.onDuplicate,
      'updated_at': instance.updatedAt.toIso8601String(),
    };
