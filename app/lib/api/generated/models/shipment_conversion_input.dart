// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'shipment_conversion_input.g.dart';

/// A verified conversion of an order line's quantity to the stock unit it shipped in.
@JsonSerializable()
class ShipmentConversionInput {
  const ShipmentConversionInput({
    required this.note,
    required this.orderedStockQuantity,
    required this.stockUnit,
  });
  
  factory ShipmentConversionInput.fromJson(Map<String, Object?> json) => _$ShipmentConversionInputFromJson(json);
  
  /// Why the conversion is right: where it was verified (packing slip, supplier data sheet, …).
  final String note;

  /// The whole ordered quantity of the order line, expressed in `stock_unit`; at least what has.
  /// shipped, at most four decimals.
  @JsonKey(name: 'ordered_stock_quantity')
  final String orderedStockQuantity;

  /// The stock unit of the shipped delivery lines of the order line.
  @JsonKey(name: 'stock_unit')
  final String stockUnit;

  Map<String, Object?> toJson() => _$ShipmentConversionInputToJson(this);
}
