//! Decoding must survive enumeration values Apple adds.

use app_store_server_library::models::additional_transaction_reason::AdditionalTransactionReason;
use app_store_server_library::models::auto_renew_status::AutoRenewStatus;
use app_store_server_library::models::group_type::GroupType;
use app_store_server_library::models::in_app_ownership_type::InAppOwnershipType;
use app_store_server_library::models::invitation_management::InvitationManagement;
use app_store_server_library::models::jws_renewal_info_decoded_payload::JWSRenewalInfoDecodedPayload;
use app_store_server_library::models::jws_transaction_decoded_payload::JWSTransactionDecodedPayload;
use app_store_server_library::models::notification_type_v2::NotificationTypeV2;
use app_store_server_library::models::offer_type::OfferType;
use app_store_server_library::models::product_type::ProductType;
use app_store_server_library::models::response_body_v2_decoded_payload::ResponseBodyV2DecodedPayload;
use app_store_server_library::models::revocation_type::RevocationType;
use app_store_server_library::models::role::Role;
use app_store_server_library::models::status::Status;
use app_store_server_library::models::store_type::StoreType;
use app_store_server_library::models::subtype::Subtype;
use app_store_server_library::models::token_type::TokenType;

// ---------------------------------------------------------------------------
// String-backed enumerations
// ---------------------------------------------------------------------------

#[test]
fn unknown_string_value_decodes_into_not_supported() {
    let parsed: ProductType = serde_json::from_str("\"Holographic Subscription\"").expect("must decode leniently");
    assert_eq!(
        parsed,
        ProductType::NotSupported("Holographic Subscription".to_string())
    );
}

#[test]
fn known_string_value_still_decodes_into_its_variant() {
    let parsed: ProductType = serde_json::from_str("\"Consumable\"").expect("must decode");
    assert_eq!(parsed, ProductType::Consumable);
}

#[test]
fn unknown_string_value_round_trips_unchanged() {
    let parsed: NotificationTypeV2 = serde_json::from_str("\"FUTURE_NOTIFICATION\"").expect("must decode leniently");
    assert_eq!(
        parsed,
        NotificationTypeV2::NotSupported("FUTURE_NOTIFICATION".to_string())
    );

    // Forwarding a payload we did not fully understand must not corrupt it.
    assert_eq!(
        serde_json::to_string(&parsed).expect("must serialize"),
        "\"FUTURE_NOTIFICATION\""
    );
}

// ---------------------------------------------------------------------------
// Integer-backed enumerations
// ---------------------------------------------------------------------------

#[test]
fn unknown_integer_value_decodes_into_not_supported() {
    let parsed: Status = serde_json::from_str("99").expect("must decode leniently");
    assert_eq!(parsed, Status::NotSupported(99));
}

#[test]
fn known_integer_value_still_decodes_into_its_variant() {
    let parsed: Status = serde_json::from_str("1").expect("must decode");
    assert_eq!(parsed, Status::Active);
}

#[test]
fn retention_offer_type_round_trips() {
    let parsed: OfferType = serde_json::from_str("5").expect("must decode");
    assert_eq!(parsed, OfferType::RetentionOffer);
    assert_eq!(serde_json::to_string(&parsed).expect("must serialize"), "5");
}

#[test]
fn unknown_integer_value_round_trips_unchanged() {
    let parsed: OfferType = serde_json::from_str("42").expect("must decode leniently");
    assert_eq!(parsed, OfferType::NotSupported(42));
    assert_eq!(
        serde_json::to_string(&parsed).expect("must serialize"),
        "42"
    );
}

#[test]
fn known_integer_value_round_trips_to_its_wire_value() {
    let parsed: AutoRenewStatus = serde_json::from_str("1").expect("must decode");
    assert_eq!(parsed, AutoRenewStatus::On);
    assert_eq!(serde_json::to_string(&parsed).expect("must serialize"), "1");
}

// ---------------------------------------------------------------------------
// The behavior that motivated all of the above
// ---------------------------------------------------------------------------

#[test]
fn unknown_value_does_not_discard_the_rest_of_the_transaction() {
    let payload = r#"{
        "transactionId": "12345",
        "originalTransactionId": "54321",
        "bundleId": "com.example",
        "type": "Holographic Subscription",
        "inAppOwnershipType": "TELEPATHICALLY_SHARED",
        "revocationReason": 77,
        "price": 10990,
        "currency": "USD"
    }"#;

    let transaction: JWSTransactionDecodedPayload =
        serde_json::from_str(payload).expect("unknown values must not fail the payload");

    // The unrecognized values are preserved rather than dropped.
    assert_eq!(
        transaction.r#type,
        Some(ProductType::NotSupported(
            "Holographic Subscription".to_string()
        ))
    );

    // Every surrounding field still decodes, which is the point of the change.
    assert_eq!(transaction.transaction_id.as_deref(), Some("12345"));
    assert_eq!(
        transaction
            .original_transaction_id
            .as_deref(),
        Some("54321")
    );
    assert_eq!(transaction.bundle_id.as_deref(), Some("com.example"));
    assert_eq!(transaction.price, Some(10990));
    assert_eq!(transaction.currency.as_deref(), Some("USD"));
}

#[test]
fn unknown_value_does_not_discard_the_rest_of_the_notification() {
    let payload = r#"{
        "notificationType": "FUTURE_NOTIFICATION",
        "subtype": "FUTURE_SUBTYPE",
        "notificationUUID": "002e14d5-51f5-4503-b5a8-c3a1af68eb20",
        "version": "2.0"
    }"#;

    let notification: ResponseBodyV2DecodedPayload =
        serde_json::from_str(payload).expect("unknown values must not fail the payload");

    assert_eq!(
        notification.notification_type,
        Some(NotificationTypeV2::NotSupported(
            "FUTURE_NOTIFICATION".to_string()
        ))
    );
    assert_eq!(
        notification.subtype,
        Some(Subtype::NotSupported("FUTURE_SUBTYPE".to_string()))
    );
    assert_eq!(
        notification
            .notification_uuid
            .as_deref(),
        Some("002e14d5-51f5-4503-b5a8-c3a1af68eb20")
    );
    assert_eq!(notification.version.as_deref(), Some("2.0"));
}

#[test]
fn unknown_integer_value_does_not_discard_the_rest_of_the_renewal_info() {
    let payload = r#"{
        "originalTransactionId": "12345",
        "autoRenewProductId": "com.example.product",
        "autoRenewStatus": 7,
        "expirationIntent": 99,
        "currency": "USD"
    }"#;

    let renewal: JWSRenewalInfoDecodedPayload =
        serde_json::from_str(payload).expect("unknown values must not fail the payload");

    assert_eq!(
        renewal.auto_renew_status,
        Some(AutoRenewStatus::NotSupported(7))
    );
    assert_eq!(
        renewal
            .original_transaction_id
            .as_deref(),
        Some("12345")
    );
    assert_eq!(
        renewal.auto_renew_product_id.as_deref(),
        Some("com.example.product")
    );
    assert_eq!(renewal.currency.as_deref(), Some("USD"));
}

// ---------------------------------------------------------------------------
// App Store Server API 1.22 values
// ---------------------------------------------------------------------------

#[test]
fn multiseat_enum_values_decode_and_round_trip() {
    let ownership: InAppOwnershipType = serde_json::from_str("\"ASSIGNED\"").expect("must decode");
    assert_eq!(ownership, InAppOwnershipType::Assigned);
    assert_eq!(ownership.raw_value(), "ASSIGNED");

    let revocation: RevocationType = serde_json::from_str("\"ASSIGNMENT_REVOKE\"").expect("must decode");
    assert_eq!(revocation, RevocationType::AssignmentRevoke);
    assert_eq!(
        serde_json::to_string(&revocation).expect("must serialize"),
        "\"ASSIGNMENT_REVOKE\""
    );

    let store_type: StoreType = serde_json::from_str("\"CONSUMER\"").expect("must decode");
    assert_eq!(store_type, StoreType::Consumer);

    let group_type: GroupType = serde_json::from_str("\"ORGANIZATION\"").expect("must decode");
    assert_eq!(group_type, GroupType::Organization);
    let group_type: GroupType = serde_json::from_str("\"FAMILY\"").expect("must decode leniently");
    assert_eq!(group_type, GroupType::NotSupported("FAMILY".to_string()));

    let role: Role = serde_json::from_str("\"ADMIN\"").expect("must decode");
    assert_eq!(role, Role::Admin);
    let role: Role = serde_json::from_str("\"NONE\"").expect("must decode");
    assert_eq!(role, Role::None);
}

// ---------------------------------------------------------------------------
// App Store Server API 1.23 values
// ---------------------------------------------------------------------------

#[test]
fn multiseat_seat_management_enum_values_decode_and_round_trip() {
    let management: InvitationManagement = serde_json::from_str("\"APPLE\"").expect("must decode");
    assert_eq!(management, InvitationManagement::Apple);
    let management: InvitationManagement = serde_json::from_str("\"DEVELOPER\"").expect("must decode");
    assert_eq!(management, InvitationManagement::Developer);
    assert_eq!(management.raw_value(), "DEVELOPER");
    let management: InvitationManagement = serde_json::from_str("\"PARTNER\"").expect("must decode leniently");
    assert_eq!(
        management,
        InvitationManagement::NotSupported("PARTNER".to_string())
    );
    assert_eq!(
        serde_json::to_string(&management).expect("must serialize"),
        "\"PARTNER\""
    );

    let reason: AdditionalTransactionReason = serde_json::from_str("\"SEAT_ADDITION\"").expect("must decode");
    assert_eq!(reason, AdditionalTransactionReason::SeatAddition);
    assert_eq!(
        serde_json::to_string(&reason).expect("must serialize"),
        "\"SEAT_ADDITION\""
    );
    let reason: AdditionalTransactionReason = serde_json::from_str("\"UPGRADE\"").expect("must decode leniently");
    assert_eq!(
        reason,
        AdditionalTransactionReason::NotSupported("UPGRADE".to_string())
    );
    assert_eq!(reason.raw_value(), "UPGRADE");
}

#[test]
fn unknown_invitation_management_does_not_discard_the_rest_of_the_transaction() {
    let transaction: JWSTransactionDecodedPayload = serde_json::from_str(
        r#"{"transactionId":"1","quantity":3,"multiSeatInfo":{"invitationManagement":"PARTNER","revokedSeatQuantity":1},"additionalTransactionReason":"SEAT_ADDITION"}"#,
    )
    .expect("must decode");
    let info = transaction
        .multi_seat_info
        .expect("Expect multi_seat_info");
    assert_eq!(
        info.invitation_management,
        Some(InvitationManagement::NotSupported("PARTNER".to_string()))
    );
    assert_eq!(info.revoked_seat_quantity, Some(1));
    assert_eq!(transaction.quantity, Some(3));
}

// ---------------------------------------------------------------------------
// App Store Server Notifications multiseat and token-type values
// ---------------------------------------------------------------------------

#[test]
fn notification_multiseat_enum_values_decode_and_round_trip() {
    let cases = [
        ("\"INCREASE_QUANTITY\"", Subtype::IncreaseQuantity),
        ("\"DECREASE_QUANTITY\"", Subtype::DecreaseQuantity),
        ("\"SEATS\"", Subtype::Seats),
    ];
    for (wire, expected) in cases {
        let subtype: Subtype = serde_json::from_str(wire).expect("must decode");
        assert_eq!(subtype, expected);
        assert_eq!(
            serde_json::to_string(&subtype).expect("must serialize"),
            wire
        );
    }

    let notification_type: NotificationTypeV2 = serde_json::from_str("\"UNCLAIM_SEATS\"").expect("must decode");
    assert_eq!(notification_type, NotificationTypeV2::UnclaimSeats);
    assert_eq!(notification_type.raw_value(), "UNCLAIM_SEATS");

    let token_type: TokenType = serde_json::from_str("\"CORE_TECHNOLOGY\"").expect("must decode");
    assert_eq!(token_type, TokenType::CoreTechnology);
    assert_eq!(
        serde_json::to_string(&token_type).expect("must serialize"),
        "\"CORE_TECHNOLOGY\""
    );
}
