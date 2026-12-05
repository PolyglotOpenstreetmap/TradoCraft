// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'order_line_edit.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

OrderLineEdit _$OrderLineEditFromJson(Map<String, dynamic> json) =>
    OrderLineEdit(
      position: (json['position'] as num).toInt(),
      quantity: json['quantity'] as String,
      clearDeliveryDate: json['clear_delivery_date'] as bool?,
      deliveryDate: json['delivery_date'] == null
          ? null
          : DateTime.parse(json['delivery_date'] as String),
      description: json['description'] as String?,
      lineDiscountPercent: json['line_discount_percent'] as String?,
    );

Map<String, dynamic> _$OrderLineEditToJson(OrderLineEdit instance) =>
    <String, dynamic>{
      'clear_delivery_date': ?instance.clearDeliveryDate,
      'delivery_date': ?instance.deliveryDate?.toIso8601String(),
      'description': ?instance.description,
      'line_discount_percent': ?instance.lineDiscountPercent,
      'position': instance.position,
      'quantity': instance.quantity,
    };
