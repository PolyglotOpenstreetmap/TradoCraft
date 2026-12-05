// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'supplier_closure.g.dart';

/// A closure period during which a supplier cannot accept or ship orders (ADR 0105).
@JsonSerializable()
class SupplierClosure {
  const SupplierClosure({
    required this.companyId,
    required this.createdAt,
    required this.endsOn,
    required this.id,
    required this.reason,
    required this.startsOn,
    required this.supplierId,
  });
  
  factory SupplierClosure.fromJson(Map<String, Object?> json) => _$SupplierClosureFromJson(json);
  
  @JsonKey(name: 'company_id')
  final String companyId;
  @JsonKey(name: 'created_at')
  final DateTime createdAt;
  @JsonKey(name: 'ends_on')
  final DateTime endsOn;
  final String id;
  final String reason;
  @JsonKey(name: 'starts_on')
  final DateTime startsOn;
  @JsonKey(name: 'supplier_id')
  final String supplierId;

  Map<String, Object?> toJson() => _$SupplierClosureToJson(this);
}
