// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'company_user.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CompanyUser _$CompanyUserFromJson(Map<String, dynamic> json) => CompanyUser(
  displayName: json['display_name'] as String,
  id: json['id'] as String,
  technician: json['technician'] as bool,
);

Map<String, dynamic> _$CompanyUserToJson(CompanyUser instance) =>
    <String, dynamic>{
      'display_name': instance.displayName,
      'id': instance.id,
      'technician': instance.technician,
    };
