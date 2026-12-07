// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'company_user.g.dart';

/// A colleague in the active company (for assigning tickets, owners, ...). Every member can read.
/// this list, so it names people and no more; e-mail addresses and roles are under `/admin/users`.
@JsonSerializable()
class CompanyUser {
  const CompanyUser({
    required this.displayName,
    required this.id,
    required this.technician,
  });
  
  factory CompanyUser.fromJson(Map<String, Object?> json) => _$CompanyUserFromJson(json);
  
  @JsonKey(name: 'display_name')
  final String displayName;
  final String id;

  /// Has the technician role, so can be chosen for field service work.
  final bool technician;

  Map<String, Object?> toJson() => _$CompanyUserToJson(this);
}
