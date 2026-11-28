// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'column_value.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ColumnValue _$ColumnValueFromJson(Map<String, dynamic> json) => ColumnValue(
  rows: (json['rows'] as num).toInt(),
  value: json['value'] as String,
  label: json['label'] as String?,
);

Map<String, dynamic> _$ColumnValueToJson(ColumnValue instance) =>
    <String, dynamic>{
      'label': ?instance.label,
      'rows': instance.rows,
      'value': instance.value,
    };
