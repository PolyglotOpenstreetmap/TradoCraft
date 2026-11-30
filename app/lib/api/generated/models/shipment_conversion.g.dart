// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'shipment_conversion.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ShipmentConversion _$ShipmentConversionFromJson(Map<String, dynamic> json) =>
    ShipmentConversion(
      orderLineId: json['order_line_id'] as String,
      orderedStockQuantity: json['ordered_stock_quantity'] as String,
      shippedStockQuantity: json['shipped_stock_quantity'] as String,
      stockUnit: json['stock_unit'] as String,
    );

Map<String, dynamic> _$ShipmentConversionToJson(ShipmentConversion instance) =>
    <String, dynamic>{
      'order_line_id': instance.orderLineId,
      'ordered_stock_quantity': instance.orderedStockQuantity,
      'shipped_stock_quantity': instance.shippedStockQuantity,
      'stock_unit': instance.stockUnit,
    };
