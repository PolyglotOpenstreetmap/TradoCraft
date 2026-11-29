// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'create_job.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CreateJob _$CreateJobFromJson(Map<String, dynamic> json) => CreateJob(
  dryRun: json['dry_run'] as bool,
  entity: json['entity'] as String,
  fileId: json['file_id'] as String,
  columns: (json['columns'] as List<dynamic>?)
      ?.map((e) => ColumnPair.fromJson(e as Map<String, dynamic>))
      .toList(),
  filters: (json['filters'] as List<dynamic>?)
      ?.map((e) => RowFilter.fromJson(e as Map<String, dynamic>))
      .toList(),
  matchOn: json['match_on'] == null
      ? null
      : MatchOn.fromJson(json['match_on'] as String),
  onDuplicate: json['on_duplicate'] == null
      ? null
      : OnDuplicate.fromJson(json['on_duplicate'] as String),
  sheet: json['sheet'] as String?,
  skipUnmatchedProducts: json['skip_unmatched_products'] as bool?,
);

Map<String, dynamic> _$CreateJobToJson(CreateJob instance) => <String, dynamic>{
  'columns': ?instance.columns,
  'dry_run': instance.dryRun,
  'entity': instance.entity,
  'file_id': instance.fileId,
  'filters': ?instance.filters,
  'match_on': ?instance.matchOn,
  'on_duplicate': ?instance.onDuplicate,
  'sheet': ?instance.sheet,
  'skip_unmatched_products': ?instance.skipUnmatchedProducts,
};
