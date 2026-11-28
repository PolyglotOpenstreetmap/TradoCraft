// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'column_values.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ColumnValues _$ColumnValuesFromJson(Map<String, dynamic> json) => ColumnValues(
  truncated: json['truncated'] as bool,
  values: (json['values'] as List<dynamic>)
      .map((e) => ColumnValue.fromJson(e as Map<String, dynamic>))
      .toList(),
);

Map<String, dynamic> _$ColumnValuesToJson(ColumnValues instance) =>
    <String, dynamic>{
      'truncated': instance.truncated,
      'values': instance.values,
    };
