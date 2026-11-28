// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'row_filter.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

RowFilter _$RowFilterFromJson(Map<String, dynamic> json) => RowFilter(
  column: json['column'] as String,
  op: FilterOp.fromJson(json['op'] as String),
  value: json['value'] as String?,
);

Map<String, dynamic> _$RowFilterToJson(RowFilter instance) => <String, dynamic>{
  'column': instance.column,
  'op': instance.op,
  'value': ?instance.value,
};
