// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'new_supplier_closure_input.g.dart';

/// Payload to add a closure range to a supplier.
@JsonSerializable()
class NewSupplierClosureInput {
  const NewSupplierClosureInput({
    required this.endsOn,
    required this.startsOn,
    this.reason,
  });
  
  factory NewSupplierClosureInput.fromJson(Map<String, Object?> json) => _$NewSupplierClosureInputFromJson(json);
  
  @JsonKey(name: 'ends_on')
  final DateTime endsOn;
  @JsonKey(includeIfNull: false)
  final String? reason;
  @JsonKey(name: 'starts_on')
  final DateTime startsOn;

  Map<String, Object?> toJson() => _$NewSupplierClosureInputToJson(this);
}
