// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'new_supplier_closure_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

NewSupplierClosureInput _$NewSupplierClosureInputFromJson(
  Map<String, dynamic> json,
) => NewSupplierClosureInput(
  endsOn: DateTime.parse(json['ends_on'] as String),
  startsOn: DateTime.parse(json['starts_on'] as String),
  reason: json['reason'] as String?,
);

Map<String, dynamic> _$NewSupplierClosureInputToJson(
  NewSupplierClosureInput instance,
) => <String, dynamic>{
  'ends_on': instance.endsOn.toIso8601String(),
  'reason': ?instance.reason,
  'starts_on': instance.startsOn.toIso8601String(),
};
