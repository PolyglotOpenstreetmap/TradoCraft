// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'shipment_conversion.g.dart';

/// The conversion of an order line's quantity to the stock unit it shipped in.
@JsonSerializable()
class ShipmentConversion {
  const ShipmentConversion({
    required this.orderLineId,
    required this.orderedStockQuantity,
    required this.shippedStockQuantity,
    required this.stockUnit,
  });
  
  factory ShipmentConversion.fromJson(Map<String, Object?> json) => _$ShipmentConversionFromJson(json);
  
  @JsonKey(name: 'order_line_id')
  final String orderLineId;
  @JsonKey(name: 'ordered_stock_quantity')
  final String orderedStockQuantity;

  /// What has shipped for the order line so far, in `stock_unit`.
  @JsonKey(name: 'shipped_stock_quantity')
  final String shippedStockQuantity;
  @JsonKey(name: 'stock_unit')
  final String stockUnit;

  Map<String, Object?> toJson() => _$ShipmentConversionToJson(this);
}
