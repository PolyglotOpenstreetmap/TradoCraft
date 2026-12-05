// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'supplier_closure.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SupplierClosure _$SupplierClosureFromJson(Map<String, dynamic> json) =>
    SupplierClosure(
      companyId: json['company_id'] as String,
      createdAt: DateTime.parse(json['created_at'] as String),
      endsOn: DateTime.parse(json['ends_on'] as String),
      id: json['id'] as String,
      reason: json['reason'] as String,
      startsOn: DateTime.parse(json['starts_on'] as String),
      supplierId: json['supplier_id'] as String,
    );

Map<String, dynamic> _$SupplierClosureToJson(SupplierClosure instance) =>
    <String, dynamic>{
      'company_id': instance.companyId,
      'created_at': instance.createdAt.toIso8601String(),
      'ends_on': instance.endsOn.toIso8601String(),
      'id': instance.id,
      'reason': instance.reason,
      'starts_on': instance.startsOn.toIso8601String(),
      'supplier_id': instance.supplierId,
    };
