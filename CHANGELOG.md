# Changelog

All notable changes to this project are documented in this file.

## [Unreleased]

### Supported API versions

- App Store Server API updated to 1.25.
- App Store Server Notifications updated to 2.23.

### Added

- `AppStoreServerApiClient::get_customer_groups` ([Get Customer Groups](https://developer.apple.com/documentation/appstoreserverapi/get-customer-groups)) and `AppStoreServerApiClient::get_group_members` ([Get Group Members](https://developer.apple.com/documentation/appstoreserverapi/get-group-members)) for multiseat purchases. Sandbox only.
- Models `GetCustomerGroupsResponse`, `GetGroupMembersResponse`, `GroupEntry`, `GroupMemberEntry`, `RoleEntry`, `GroupType` and `Role`.
- `StoreType` and the `store_type` field on `AppTransaction`.
- `InAppOwnershipType::Assigned` and `RevocationType::AssignmentRevoke`.
- `ApiErrorCode` variants `GroupNotFound` (4040022), `InvalidGroupId` (4000225), `InvalidLimit` (4000004), `InvalidAssignedTransactionNotSupported` (4000227) and `AssignedSubscriptionExtensionIneligible` (4030028).
- `AppStoreServerApiClient::get_seat_info` ([Get Seat Info](https://developer.apple.com/documentation/appstoreserverapi/get-seat-info)), `AppStoreServerApiClient::claim_seat` ([Claim Seat](https://developer.apple.com/documentation/appstoreserverapi/claim-seat)), `AppStoreServerApiClient::unclaim_seat` ([Unclaim Seat](https://developer.apple.com/documentation/appstoreserverapi/unclaim-seat)) and `AppStoreServerApiClient::associate_seat` ([Associate Seat](https://developer.apple.com/documentation/appstoreserverapi/associate-seat)) for Group Purchases subscriptions with developer-hosted invitations. Sandbox only.
- Models `GetSeatInfoResponse`, `ClaimSeatRequest`, `ClaimSeatResponse`, `AssociateSeatRequest`, `TransactionMultiSeatInfo`, `RenewalMultiSeatInfo`, `MultiSeatPriceTier`, `InvitationManagement` and `AdditionalTransactionReason`.
- `multi_seat_info` and `additional_transaction_reason` fields on `JWSTransactionDecodedPayload`; `multi_seat_info` and `renewal_quantity` fields on `JWSRenewalInfoDecodedPayload`.
- `ApiErrorCode` variants `BundleTransactionIdNotSupported` (4000241), `NoAvailableSeats` (4000251), `TransactionNotDevManagedGroup` (4000273), `SubscriptionNotActive` (4030039), `AppTransactionIdNotFound` (4040023) and `SeatClaimIdNotFound` (4040025).
- `OfferType::RetentionOffer` (5).
- Models `AdvancedCommerceBundleItem`, `AdvancedCommerceSeatPriceTier` and `AdvancedCommercePartner`.
- `bundle_item`, `partners` and `seat_price_tiers` fields on `AdvancedCommerceTransactionItem`; `bundle_item`, `partners` and `seat_renewal_price_tiers` fields on `AdvancedCommerceRenewalItem`.
- `revoked_seat_quantity` field on `AdvancedCommerceRefund`.
- `NotificationTypeV2::UnclaimSeats`, the `UnclaimInfo` model and the `unclaim_info` field on `ResponseBodyV2DecodedPayload` for Group Purchases subscriptions with developer-hosted invitations. `SignedDataVerifier::verify_and_decode_notification` reads the bundle ID, app Apple ID and environment from `unclaim_info` for these notifications.
- `Subtype` variants `IncreaseQuantity` and `DecreaseQuantity` (for `DID_CHANGE_RENEWAL_PREF`) and `Seats` (for `REFUND`).
- `TokenType::CoreTechnology`.

### Changed

- `JWSTransactionDecodedPayload::quantity` docs now note that it also reports the number of seats for a multiseat subscription purchase.

## [6.0.2]

### Changed

- Raised the minimum supported Rust version to 1.89.0.
- Updated `x509-validator` to 0.3.2.
- Updated dependencies: `aws-lc-rs`, `rsa`, `sha2`, `serde_json`, `uuid` and `tokio`.

## [6.0.1]

### Added

- `NotificationTypeV2::raw_value()`, returning the string Apple sends in `notificationType`.

### Changed

- Updated `x509-validator` to 0.3.1.
- Updated dependencies: `aws-lc-rs`, `serde_with`, `uuid`, `reqwest` and `thiserror`.

### Removed

- The unused `serde_repr` dependency.

## [6.0.0]

A major release that restructures the crate to mirror the Swift reference library, makes the crypto backend pluggable, and updates the models to the latest Apple API versions.

### Supported API versions

| API | 4.3.0 | 6.0.0 |
|-----|-------|-------|
| App Store Server API | 1.19 | 1.21 |
| Retention Messaging API | 1.3 | 1.5 |
| Advanced Commerce API | 1.2 | 1.2 |

### Added

- **Pluggable crypto backends.** Every cryptographic operation now goes through a `CryptoProvider`, backed by one of three mutually interchangeable implementations selected by crate feature:
  - `aws_lc` — [aws-lc-rs](https://github.com/aws/aws-lc-rs) (fastest)
  - `ring` — [ring](https://github.com/briansmith/ring)
  - `rust_crypto` — pure Rust 

- `IntroductoryOfferEligibilitySignatureCreator` for signing introductory offer eligibility JWS.
- Explicit reqwest TLS backend features, `reqwest-tls-rustls` and `reqwest-tls-native`. Enabling the reqwest transport without a TLS backend is now a compile error rather than a runtime connection failure.

### Changed

Breaking changes are listed in the migration table below.

- Certificate chain verification is delegated to the [`x509-validator`](https://github.com/namecare/x509-validator) crate.
- Module layout, API client method names, and model naming now follow the Swift library.
- API responses with no body are handled correctly by status code.

### Removed

- **The `ocsp` feature.** Online certificate revocation checking is no longer part of this crate; chain verification moved to `x509-validator`.
- The `primitives` module (renamed to `models`) and the `api_client::api` module tree.

## [4.3.0] and earlier

See the [release history](https://github.com/namecare/app-store-server-library-rust/releases).