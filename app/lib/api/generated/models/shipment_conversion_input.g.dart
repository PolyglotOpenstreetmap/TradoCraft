// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'shipment_conversion_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ShipmentConversionInput _$ShipmentConversionInputFromJson(
  Map<String, dynamic> json,
) => ShipmentConversionInput(
  note: json['note'] as String,
  orderedStockQuantity: json['ordered_stock_quantity'] as String,
  stockUnit: json['stock_unit'] as String,
);

Map<String, dynamic> _$ShipmentConversionInputToJson(
  ShipmentConversionInput instance,
) => <String, dynamic>{
  'note': instance.note,
  'ordered_stock_quantity': instance.orderedStockQuantity,
  'stock_unit': instance.stockUnit,
};
