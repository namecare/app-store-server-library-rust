# Changelog

All notable changes to this project are documented in this file.

## [7.0.0]

### Supported API versions

- App Store Server API updated to 1.25.
- App Store Server Notifications updated to 2.23.
- Advanced Commerce API updated to 1.3.
- Retention Messaging API updated to 1.6.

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
- `ImageSize::UniversalAsset` and `ApiErrorCode::BadRequestInvalidTextField` (4000250) for the Retention Messaging API.
- Models `AdvancedCommerceBundleItem`, `AdvancedCommerceSeatPriceTier` and `AdvancedCommercePartner`.
- `bundle_item`, `partners` and `seat_price_tiers` fields on `AdvancedCommerceTransactionItem`; `bundle_item`, `partners` and `seat_renewal_price_tiers` fields on `AdvancedCommerceRenewalItem`.
- `revoked_seat_quantity` field on `AdvancedCommerceRefund`.
- `NotificationTypeV2::UnclaimSeats`, the `UnclaimInfo` model and the `unclaim_info` field on `ResponseBodyV2DecodedPayload` for Group Purchases subscriptions with developer-hosted invitations. `SignedDataVerifier::verify_and_decode_notification` reads the bundle ID, app Apple ID and environment from `unclaim_info` for these notifications.
- `Subtype` variants `IncreaseQuantity` and `DecreaseQuantity` (for `DID_CHANGE_RENEWAL_PREF`) and `Seats` (for `REFUND`).
- `TokenType::CoreTechnology`.
- Advanced Commerce API 1.3 version 2 requests: `AdvancedCommerceOneTimeChargeCreateRequest`, `AdvancedCommerceSubscriptionCreateRequest`, `AdvancedCommerceSubscriptionModifyInAppRequest`, `AdvancedCommerceSubscriptionReactivateInAppRequest`, `AdvancedCommerceSubscriptionPriceChangeRequest`, `AdvancedCommerceSubscriptionChangeMetadataRequest`, `AdvancedCommerceSubscriptionMigrateRequest` and `AdvancedCommerceRequestRefundRequest`, with their items `AdvancedCommerceOneTimeChargeItem`, `AdvancedCommerceSubscriptionCreateItem`, `AdvancedCommerceSubscriptionModifyChangeItem`, `AdvancedCommerceSubscriptionPriceChangeItem`, `AdvancedCommerceSubscriptionChangeMetadataItem`, `AdvancedCommerceSubscriptionMigrateItem`, `AdvancedCommerceRefundItem`, `AdvancedCommerceOffer`, and the bundle items `AdvancedCommerceCreateBundleItem` ([BundleItem](https://developer.apple.com/documentation/advancedcommerceapi/bundleitem)), `AdvancedCommerceModifyBundleItem`, `AdvancedCommerceChangeMetadataBundleItem` and `AdvancedCommerceMigrateBundleItem`.
- `AdvancedCommerceInAppRequestVersion::V2`.
- `AdvancedCommerceTransactionsResponse` and `AdvancedCommerceTransaction`, returned by the version 2 server endpoints.
- Multiseat purchases with the Advanced Commerce API (sandbox only): `seat_price_tiers` and `final_quantity` on `AdvancedCommerceSubscriptionCreateItem` and `AdvancedCommerceSubscriptionModifyChangeItem`, `seat_price_tiers` on `AdvancedCommerceSubscriptionPriceChangeItem`, and `revoke_seat_quantity` on `AdvancedCommerceSubscriptionRevokeRequest`. `AdvancedCommerceSeatPriceTier` and `AdvancedCommercePartner` gain constructors for use in requests and skip absent fields when serialized.
- Advanced Commerce `ApiErrorCode` variants `TooManySeatPriceTiersError` (4000266), `InvalidMaximumSeatQuantityError` (4000267), `SeatPriceTiersNotDecreasingError` (4000268), `SeatPriceTiersNotAllowedForBundleError` (4000269), `PriceNotAllowedWithSeatPriceTiersError` (4000270), `FinalQuantityAndSeatPriceTiersNotPairedError` (4000279), `InvalidFinalQuantityError` (4000280), `SeatDecreaseNotAllowedError` (4000281), `AddSeatsMustBeSoleChangeError` (4000282), `AddSeatsRequiresImmediateEffectiveError` (4000285), `SeatPriceTiersRequiredError` (4000287), `CustomRefundWithRevokeNotAllowedForMultiSeatSubscriptionError` (4000288), `InvalidRevokeSeatQuantityError` (4000289), `RevokeSeatQuantityRequiresMultiSeatSubscriptionError` (4000290) and `SubsForGroupsRequiresLatestVersionError` (4000298).

### Changed

- **Breaking:** the Advanced Commerce request types now follow Apple's naming, where the plain names are version 2 and the earlier shapes carry a `V1` suffix. The existing types and their modules are renamed: `AdvancedCommerceOffer` → `AdvancedCommerceOfferV1`, `AdvancedCommerceOneTimeChargeCreateRequest` → `…V1`, `AdvancedCommerceOneTimeChargeItem` → `…V1`, `AdvancedCommerceSubscriptionCreateRequest` → `…V1`, `AdvancedCommerceSubscriptionCreateItem` → `…V1`, `AdvancedCommerceSubscriptionModifyInAppRequest` → `…V1`, `AdvancedCommerceSubscriptionModifyChangeItem` → `…V1`, `AdvancedCommerceSubscriptionReactivateInAppRequest` → `…V1`, `AdvancedCommerceSubscriptionPriceChangeRequest` → `…V1`, `AdvancedCommerceSubscriptionPriceChangeItem` → `…V1`, `AdvancedCommerceSubscriptionChangeMetadataRequest` → `…V1`, `AdvancedCommerceSubscriptionChangeMetadataItem` → `…V1`, `AdvancedCommerceSubscriptionMigrateRequest` → `…V1`, `AdvancedCommerceSubscriptionMigrateItem` → `…V1` and `AdvancedCommerceRequestRefundRequest` → `…V1` (module names gain `_v1`, e.g. `models::advanced_commerce_subscription_create_request_v1`).
- **Breaking:** `AdvancedCommerceApiClient::change_subscription_price`, `change_subscription_metadata`, `migrate_subscription` and `request_transaction_refund` now call the `/advancedCommerce/v2/…` endpoints with the version 2 request types and return `AdvancedCommerceTransactionsResponse`. The version 1 endpoints are available as `change_subscription_price_v1`, `change_subscription_metadata_v1`, `migrate_subscription_v1` and `request_transaction_refund_v1`.
- **Breaking:** `AdvancedCommerceTransactionItem::offer` and `AdvancedCommerceRenewalItem::offer` are now `AdvancedCommerceOfferInfo`, whose fields are all optional, so decoding no longer fails for offers without a `reason`, such as offers from version 2 requests.
- `JWSTransactionDecodedPayload::quantity` docs now note that it also reports the number of seats for a multiseat subscription purchase.
- Updated `x509-validator` to 0.4.0.
- Updated dependencies: `rsa` (0.10.0), `sha2`, `serde_with`, `uuid`, `http` and `regex`.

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