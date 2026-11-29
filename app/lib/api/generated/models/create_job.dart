// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'column_pair.dart';
import 'match_on.dart';
import 'on_duplicate.dart';
import 'row_filter.dart';

part 'create_job.g.dart';

@JsonSerializable()
class CreateJob {
  const CreateJob({
    required this.dryRun,
    required this.entity,
    required this.fileId,
    this.columns,
    this.filters,
    this.matchOn,
    this.onDuplicate,
    this.sheet,
    this.skipUnmatchedProducts,
  });
  
  factory CreateJob.fromJson(Map<String, Object?> json) => _$CreateJobFromJson(json);
  
  /// `file column -> field` pairs; absent or empty means the header names our columns exactly.
  @JsonKey(includeIfNull: false)
  final List<ColumnPair>? columns;

  /// Validate and count only.
  @JsonKey(name: 'dry_run')
  final bool dryRun;
  final String entity;
  @JsonKey(name: 'file_id')
  final String fileId;

  /// Rows for which any of these conditions holds are skipped: not checked, not imported.
  @JsonKey(includeIfNull: false)
  final List<RowFilter>? filters;

  /// How rows find their stored record; `key` when absent. `external_id` needs the field.
  /// `external_id` in the mapping (ADR 0103).
  @JsonKey(includeIfNull: false,name: 'match_on')
  final MatchOn? matchOn;

  /// What to do with rows that have the same key: `error` (default) reports them, `first` or.
  /// `last` uses that row and skips the others.
  @JsonKey(includeIfNull: false,name: 'on_duplicate')
  final OnDuplicate? onDuplicate;

  /// The sheet of a workbook; the first one when absent.
  @JsonKey(includeIfNull: false)
  final String? sheet;

  /// For Zone prices only, omit rows that refer to a product code that is not in TradoCraft.
  @JsonKey(includeIfNull: false,name: 'skip_unmatched_products')
  final bool? skipUnmatchedProducts;

  Map<String, Object?> toJson() => _$CreateJobToJson(this);
}
