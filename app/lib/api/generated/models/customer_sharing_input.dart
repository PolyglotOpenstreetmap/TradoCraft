// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'customer_sharing_input.g.dart';

@JsonSerializable()
class CustomerSharingInput {
  const CustomerSharingInput({
    required this.customerShareable,
  });
  
  factory CustomerSharingInput.fromJson(Map<String, Object?> json) => _$CustomerSharingInputFromJson(json);
  
  @JsonKey(name: 'customer_shareable')
  final bool customerShareable;

  Map<String, Object?> toJson() => _$CustomerSharingInputToJson(this);
}
