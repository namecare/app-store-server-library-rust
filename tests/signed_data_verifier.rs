use std::fs;

use app_store_server_library::crypto::{jws, CryptoProvider};
use app_store_server_library::models::additional_transaction_reason::AdditionalTransactionReason;
use app_store_server_library::models::advanced_commerce_bundle_item::AdvancedCommerceBundleItem;
use app_store_server_library::models::advanced_commerce_partner::AdvancedCommercePartner;
use app_store_server_library::models::advanced_commerce_period::AdvancedCommercePeriod;
use app_store_server_library::models::advanced_commerce_price_increase_info_status::AdvancedCommercePriceIncreaseInfoStatus;
use app_store_server_library::models::advanced_commerce_refund_reason::AdvancedCommerceRefundReason;
use app_store_server_library::models::advanced_commerce_refund_type::AdvancedCommerceRefundType;
use app_store_server_library::models::advanced_commerce_seat_price_tier::AdvancedCommerceSeatPriceTier;
use app_store_server_library::models::app_data::AppData;
use app_store_server_library::models::app_store_environment::Environment;
use app_store_server_library::models::auto_renew_status::AutoRenewStatus;
use app_store_server_library::models::billing_plan_type::BillingPlanType;
use app_store_server_library::models::consumption_request_reason::ConsumptionRequestReason;
use app_store_server_library::models::expiration_intent::ExpirationIntent;
use app_store_server_library::models::in_app_ownership_type::InAppOwnershipType;
use app_store_server_library::models::invitation_management::InvitationManagement;
use app_store_server_library::models::jws_renewal_info_decoded_payload::JWSRenewalInfoDecodedPayload;
use app_store_server_library::models::jws_transaction_decoded_payload::JWSTransactionDecodedPayload;
use app_store_server_library::models::notification_type_v2::NotificationTypeV2;
use app_store_server_library::models::offer_discount_type::OfferDiscountType;
use app_store_server_library::models::offer_type::OfferType;
use app_store_server_library::models::price_increase_status::PriceIncreaseStatus;
use app_store_server_library::models::product_type::ProductType;
use app_store_server_library::models::purchase_platform::PurchasePlatform;
use app_store_server_library::models::renewal_billing_plan_type::RenewalBillingPlanType;
use app_store_server_library::models::revocation_reason::RevocationReason;
use app_store_server_library::models::revocation_type::RevocationType;
use app_store_server_library::models::status::Status;
use app_store_server_library::models::store_type::StoreType;
use app_store_server_library::models::subtype::Subtype;
use app_store_server_library::models::transaction_reason::TransactionReason;
use app_store_server_library::models::unclaim_info::UnclaimInfo;
use app_store_server_library::signed_data_verifier::{SignedDataVerifier, SignedDataVerifierError};
use common::StringExt;
use serde_json::{Map, Value};
use uuid::Uuid;

mod common;

const ROOT_CA_BASE64_ENCODED: &str = "MIIBgjCCASmgAwIBAgIJALUc5ALiH5pbMAoGCCqGSM49BAMDMDYxCzAJBgNVBAYTAlVTMRMwEQYDVQQIDApDYWxpZm9ybmlhMRIwEAYDVQQHDAlDdXBlcnRpbm8wHhcNMjMwMTA1MjEzMDIyWhcNMzMwMTAyMjEzMDIyWjA2MQswCQYDVQQGEwJVUzETMBEGA1UECAwKQ2FsaWZvcm5pYTESMBAGA1UEBwwJQ3VwZXJ0aW5vMFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEc+/Bl+gospo6tf9Z7io5tdKdrlN1YdVnqEhEDXDShzdAJPQijamXIMHf8xWWTa1zgoYTxOKpbuJtDplz1XriTaMgMB4wDAYDVR0TBAUwAwEB/zAOBgNVHQ8BAf8EBAMCAQYwCgYIKoZIzj0EAwMDRwAwRAIgemWQXnMAdTad2JDJWng9U4uBBL5mA7WI05H7oH7c6iQCIHiRqMjNfzUAyiu9h6rOU/K+iTR0I/3Y/NSWsXHX+acc";
const XCODE_BUNDLE_ID: &str = "com.example.naturelab.backyardbirds.example";

#[test]
fn test_app_store_server_notification_decoding() {
    let test_notification_data =
        fs::read_to_string("tests/resources/mock_signed_data/testNotification").expect("Failed to read file");
    let verifier = get_signed_data_verifier(Environment::Sandbox, "com.example", None);
    let notification = verifier
        .verify_and_decode_notification(&test_notification_data)
        .unwrap();
    assert_eq!(
        notification.notification_type,
        Some(NotificationTypeV2::Test)
    );
}

#[test]
fn test_app_store_server_notification_decoding_production() {
    let test_notification_data =
        fs::read_to_string("tests/resources/mock_signed_data/testNotification").expect("Failed to read file");
    let verifier = get_signed_data_verifier(Environment::Production, "com.example", None);
    let error = verifier
        .verify_and_decode_notification(&test_notification_data)
        .err()
        .unwrap();

    assert!(matches!(error, SignedDataVerifierError::InvalidEnvironment));
}

#[test]
fn test_missing_x5c_header() {
    let missing_x5c_header_claim_data =
        fs::read_to_string("tests/resources/mock_signed_data/missingX5CHeaderClaim").expect("Failed to read file");
    let verifier = get_signed_data_verifier(Environment::Sandbox, "com.example", None);
    let result = verifier.verify_and_decode_notification(&missing_x5c_header_claim_data);
    assert!(matches!(
        result.err().unwrap(),
        SignedDataVerifierError::VerificationFailure
    ));
}

#[test]
fn test_wrong_bundle_id_for_server_notification() {
    let wrong_bundle_id_data =
        fs::read_to_string("tests/resources/mock_signed_data/wrongBundleId").expect("Failed to read file");
    let verifier = get_signed_data_verifier(Environment::Sandbox, "com.example", None);
    let result = verifier.verify_and_decode_notification(&wrong_bundle_id_data);
    assert!(matches!(
        result.err().unwrap(),
        SignedDataVerifierError::InvalidAppIdentifier
    ));
}

#[test]
fn test_wrong_app_apple_id_for_server_notification() {
    let test_notification_data =
        fs::read_to_string("tests/resources/mock_signed_data/testNotification").expect("Failed to read file");
    let verifier = get_signed_data_verifier(Environment::Production, "com.example", Some(1235));
    let result = verifier.verify_and_decode_signed_transaction(&test_notification_data);
    assert!(matches!(
        result.err().unwrap(),
        SignedDataVerifierError::InvalidAppIdentifier
    ));
}

#[test]
fn test_wrong_bundle_id_for_transaction() {
    let transaction_info_data =
        fs::read_to_string("tests/resources/mock_signed_data/transactionInfo").expect("Failed to read file");
    let verifier = get_signed_data_verifier(Environment::Sandbox, "com.example.x", None);
    let result = verifier.verify_and_decode_signed_transaction(&transaction_info_data);
    assert!(matches!(
        result.err().unwrap(),
        SignedDataVerifierError::InvalidAppIdentifier
    ));
}

#[test]
fn test_renewal_info_decoding() {
    let renewal_info_data =
        fs::read_to_string("tests/resources/mock_signed_data/renewalInfo").expect("Failed to read file");
    let verifier = get_signed_data_verifier(Environment::Sandbox, "com.example", None);
    let renewal_info = verifier
        .verify_and_decode_renewal_info(&renewal_info_data)
        .unwrap();
    assert_eq!(renewal_info.environment, Some(Environment::Sandbox));
}

#[test]
fn test_external_purchase_token_notification_decoding() {
    let signed_notification =
        create_signed_data_from_json("tests/resources/models/signedExternalPurchaseTokenNotification.json");
    let signed_data_verifier = get_signed_data_verifier(Environment::LocalTesting, "com.example", Some(55555));

    match signed_data_verifier.verify_and_decode_notification(&signed_notification) {
        Ok(notification) => {
            assert_eq!(
                Some(NotificationTypeV2::ExternalPurchaseToken),
                notification.notification_type
            );
            assert_eq!(
                Subtype::Unreported,
                notification
                    .subtype
                    .expect("Expect subtype")
            );
            assert_eq!(
                "002e14d5-51f5-4503-b5a8-c3a1af68eb20",
                notification
                    .notification_uuid
                    .as_deref()
                    .expect("Expect notificationUUID")
            );
            assert_eq!(
                "2.0",
                &notification
                    .version
                    .expect("Expect version")
            );
            assert_eq!(
                1698148900,
                notification
                    .signed_date
                    .expect("Expect signed_date")
                    .timestamp()
            );
            assert!(notification.data.is_none());
            assert!(notification.summary.is_none());
            assert!(notification
                .external_purchase_token
                .is_some());

            if let Some(external_purchase_token) = notification.external_purchase_token {
                assert_eq!(
                    "b2158121-7af9-49d4-9561-1f588205523e",
                    &external_purchase_token
                        .external_purchase_id
                        .expect("Expect external_purchase_id")
                );
                assert_eq!(
                    1698148950,
                    external_purchase_token
                        .token_creation_date
                        .unwrap()
                        .timestamp()
                );
                assert_eq!(
                    55555,
                    external_purchase_token
                        .app_apple_id
                        .unwrap()
                );
                assert_eq!(
                    "com.example",
                    &external_purchase_token
                        .bundle_id
                        .unwrap()
                );
            } else {
                panic!("External purchase token is expected to be Some, but it was None");
            }
        }
        Err(err) => {
            panic!("Failed to verify and decode app transaction: {:?}", err)
        }
    }
}

#[test]
fn test_external_purchase_token_sandbox_notification_decoding() {
    let signed_notification =
        create_signed_data_from_json("tests/resources/models/signedExternalPurchaseTokenSandboxNotification.json");
    let signed_data_verifier = get_signed_data_verifier(Environment::LocalTesting, "com.example", Some(55555));

    match signed_data_verifier.verify_and_decode_notification(&signed_notification) {
        Ok(notification) => {
            assert_eq!(
                Some(NotificationTypeV2::ExternalPurchaseToken),
                notification.notification_type
            );
            assert_eq!(
                Subtype::Unreported,
                notification
                    .subtype
                    .expect("Expect subtype")
            );
            assert_eq!(
                "002e14d5-51f5-4503-b5a8-c3a1af68eb20",
                notification
                    .notification_uuid
                    .as_deref()
                    .expect("Expect notificationUUID")
            );
            assert_eq!(
                "2.0",
                &notification
                    .version
                    .expect("Expect version")
            );
            assert_eq!(
                1698148900,
                notification
                    .signed_date
                    .expect("Expect signed_date")
                    .timestamp()
            );
            assert!(notification.data.is_none());
            assert!(notification.summary.is_none());
            assert!(notification
                .external_purchase_token
                .is_some());

            if let Some(external_purchase_token) = notification.external_purchase_token {
                assert_eq!(
                    "SANDBOX_b2158121-7af9-49d4-9561-1f588205523e",
                    &external_purchase_token
                        .external_purchase_id
                        .expect("Expect external_purchase_id")
                );
                assert_eq!(
                    1698148950,
                    external_purchase_token
                        .token_creation_date
                        .unwrap()
                        .timestamp()
                );
                assert_eq!(
                    55555,
                    external_purchase_token
                        .app_apple_id
                        .unwrap()
                );
                assert_eq!(
                    "com.example",
                    &external_purchase_token
                        .bundle_id
                        .unwrap()
                );
            } else {
                panic!("External purchase token is expected to be Some, but it was None");
            }
        }
        Err(err) => {
            panic!("Failed to verify and decode app transaction: {:?}", err)
        }
    }
}

#[test]
fn test_transaction_info_decoding() {
    let transaction_info_data =
        fs::read_to_string("tests/resources/mock_signed_data/transactionInfo").expect("Failed to read file");
    let verifier = get_signed_data_verifier(Environment::Sandbox, "com.example", None);
    let notification = verifier
        .verify_and_decode_signed_transaction(&transaction_info_data)
        .unwrap();
    assert_eq!(notification.environment, Some(Environment::Sandbox));
}

#[test]
fn test_malformed_jwt_with_too_many_parts() {
    let verifier = get_signed_data_verifier(Environment::Sandbox, "com.example", None);
    let result = verifier.verify_and_decode_notification("a.b.c.d");
    assert!(result
        .err()
        .unwrap()
        .to_string()
        .contains("InternalJWSError"));
}

#[test]
fn test_malformed_jwt_with_malformed_data() {
    let verifier = get_signed_data_verifier(Environment::Sandbox, "com.example", None);
    let result = verifier.verify_and_decode_notification("a.b.c");
    assert!(result
        .err()
        .unwrap()
        .to_string()
        .contains("InternalJWSError"));
}

fn get_signed_data_verifier(
    environment: Environment,
    bundle_id: &str,
    app_apple_id: Option<i64>,
) -> SignedDataVerifier {
    SignedDataVerifier::new(
        vec![ROOT_CA_BASE64_ENCODED
            .as_der_bytes()
            .unwrap()],
        environment,
        bundle_id.to_string(),
        app_apple_id.or(Some(1234)),
        false,
    )
    .expect("valid config")
}

#[test]
fn test_decoded_payloads_app_transaction_decoding() {
    let signed_app_transaction = create_signed_data_from_json("tests/resources/models/appTransaction.json");

    let signed_data_verifier = get_default_signed_data_verifier();

    match signed_data_verifier.verify_and_decode_app_transaction(&signed_app_transaction) {
        Ok(app_transaction) => {
            assert_eq!(
                Some(&Environment::LocalTesting),
                app_transaction.receipt_type.as_ref()
            );
            assert_eq!(
                531412,
                app_transaction
                    .app_apple_id
                    .expect("Expect app_apple_id")
            );
            assert_eq!(
                "com.example",
                app_transaction
                    .bundle_id
                    .expect("Expect bundle_id")
            );
            assert_eq!(
                "1.2.3",
                app_transaction
                    .application_version
                    .expect("Expect application_version")
            );
            assert_eq!(
                512,
                app_transaction
                    .version_external_identifier
                    .expect("Expect version_external_identifier")
            );
            assert_eq!(
                1698148900,
                app_transaction
                    .receipt_creation_date
                    .expect("Expect receipt_creation_date")
                    .timestamp()
            );
            assert_eq!(
                1698148800,
                app_transaction
                    .original_purchase_date
                    .expect("Expect original_purchase_date")
                    .timestamp()
            );
            assert_eq!(
                "1.1.2",
                app_transaction
                    .original_application_version
                    .expect("Expect original_application_version")
            );
            assert_eq!(
                "device_verification_value",
                app_transaction
                    .device_verification
                    .expect("Expect device_verification")
            );
            assert_eq!(
                "48ccfa42-7431-4f22-9908-7e88983e105a",
                app_transaction
                    .device_verification_nonce
                    .expect("Expect device_verification_nonce")
                    .to_string()
            );
            assert_eq!(
                1698148700,
                app_transaction
                    .preorder_date
                    .expect("Expect preorder_date")
                    .timestamp()
            );
            assert_eq!(
                "71134",
                app_transaction
                    .app_transaction_id
                    .expect("Expect app_transaction_id")
                    .to_string()
            );
            assert_eq!(
                PurchasePlatform::IOS,
                app_transaction
                    .original_platform
                    .expect("Expect original_platform")
            );
            assert_eq!(
                StoreType::Consumer,
                app_transaction
                    .store_type
                    .expect("Expect store_type")
            );
        }
        Err(err) => panic!("Failed to verify and decode app transaction: {:?}", err),
    }
}

#[test]
fn test_decoded_payloads_transaction_decoding() {
    let signed_transaction = create_signed_data_from_json("tests/resources/models/signedTransaction.json");

    let signed_data_verifier = get_default_signed_data_verifier();

    match signed_data_verifier.verify_and_decode_signed_transaction(&signed_transaction) {
        Ok(transaction) => {
            assert_eq!(
                "12345",
                transaction
                    .original_transaction_id
                    .as_deref()
                    .expect("Expect original_transaction_id")
            );
            assert_eq!(
                "23456",
                transaction
                    .transaction_id
                    .as_deref()
                    .expect("Expect transaction_id")
            );
            assert_eq!(
                "34343",
                transaction
                    .web_order_line_item_id
                    .as_deref()
                    .expect("Expect web_order_line_item_id")
            );
            assert_eq!(
                "com.example",
                transaction
                    .bundle_id
                    .as_deref()
                    .expect("Expect bundle_id")
            );
            assert_eq!(
                "com.example.product",
                transaction
                    .product_id
                    .as_deref()
                    .expect("Expect product_id")
            );
            assert_eq!(
                "55555",
                transaction
                    .subscription_group_identifier
                    .as_deref()
                    .expect("Expect subscription_group_identifier")
            );
            assert_eq!(
                1698148800,
                transaction
                    .original_purchase_date
                    .expect("Expect original_purchase_date")
                    .timestamp()
            );
            assert_eq!(
                1698148900,
                transaction
                    .purchase_date
                    .expect("Expect purchase_date")
                    .timestamp()
            );
            assert_eq!(
                1698148950,
                transaction
                    .revocation_date
                    .expect("Expect revocation_date")
                    .timestamp()
            );
            assert_eq!(
                1698149000,
                transaction
                    .expires_date
                    .expect("Expect expires_date")
                    .timestamp()
            );
            assert_eq!(
                1,
                transaction
                    .quantity
                    .expect("Expect quantity")
            );
            assert_eq!(
                ProductType::AutoRenewableSubscription,
                transaction.r#type.expect("Expect type")
            );
            assert_eq!(
                "7e3fb20b-4cdb-47cc-936d-99d65f608138",
                transaction
                    .app_account_token
                    .expect("Expect app_account_token")
                    .to_string()
            );
            assert_eq!(
                InAppOwnershipType::Purchased,
                transaction
                    .in_app_ownership_type
                    .expect("Expect in_app_ownership_type")
            );
            assert_eq!(
                1698148900,
                transaction
                    .signed_date
                    .expect("Expect signed_date")
                    .timestamp()
            );
            assert_eq!(
                RevocationReason::RefundedDueToIssue,
                transaction
                    .revocation_reason
                    .expect("Expect revocation_reason")
            );
            assert_eq!(
                "abc.123",
                transaction
                    .offer_identifier
                    .as_deref()
                    .expect("Expect offer_identifier")
            );
            assert!(transaction
                .is_upgraded
                .unwrap_or_default());
            assert_eq!(
                OfferType::IntroductoryOffer,
                transaction
                    .offer_type
                    .expect("Expect offer_type")
            );
            assert_eq!(
                "USA",
                transaction
                    .storefront
                    .as_deref()
                    .expect("Expect storefront")
            );
            assert_eq!(
                "143441",
                transaction
                    .storefront_id
                    .as_deref()
                    .expect("Expect storefront_id")
            );
            assert_eq!(
                TransactionReason::Purchase,
                transaction
                    .transaction_reason
                    .expect("Expect transaction_reason")
            );
            assert_eq!(
                Environment::LocalTesting,
                transaction
                    .environment
                    .expect("Expect environment")
            );
            assert_eq!(10990, transaction.price.expect("Expect price"));
            assert_eq!(
                "USD",
                transaction
                    .currency
                    .as_deref()
                    .expect("Expect currency")
            );
            assert_eq!(
                OfferDiscountType::PayAsYouGo,
                transaction
                    .offer_discount_type
                    .expect("Expect offer_discount_type")
            );
            assert_eq!(
                "71134",
                transaction
                    .app_transaction_id
                    .expect("Expect app_transaction_id")
                    .to_string()
            );
            assert_eq!(
                "P1Y",
                transaction
                    .offer_period
                    .expect("Expect offer_period")
                    .to_string()
            );

            let ac_info = transaction
                .advanced_commerce_info
                .as_ref()
                .expect("Expect advanced_commerce_info");
            let descriptors = ac_info
                .descriptors
                .as_ref()
                .expect("Expect descriptors");
            assert_eq!("Premium Plan", descriptors.description);
            assert_eq!("Premium", descriptors.display_name);
            assert_eq!(
                1500,
                ac_info
                    .estimated_tax
                    .expect("Expect estimated_tax")
            );
            assert_eq!(
                AdvancedCommercePeriod::P1M,
                ac_info
                    .period
                    .clone()
                    .expect("Expect period")
            );
            assert_eq!(
                "ref-12345",
                ac_info
                    .request_reference_id
                    .as_deref()
                    .expect("Expect request_reference_id")
            );
            assert_eq!(
                "TAX_CODE_1",
                ac_info
                    .tax_code
                    .as_deref()
                    .expect("Expect tax_code")
            );
            assert_eq!(
                8490,
                ac_info
                    .tax_exclusive_price
                    .expect("Expect tax_exclusive_price")
            );
            assert_eq!(
                "0.15",
                ac_info
                    .tax_rate
                    .as_deref()
                    .expect("Expect tax_rate")
            );
            let items = ac_info
                .items
                .as_ref()
                .expect("Expect items");
            assert_eq!(1, items.len());
            let item = &items[0];
            assert_eq!(
                "com.example.sku.premium",
                item.sku.as_deref().expect("Expect sku")
            );
            assert_eq!(
                "Premium feature",
                item.description
                    .as_deref()
                    .expect("Expect description")
            );
            assert_eq!(
                "Premium Feature",
                item.display_name
                    .as_deref()
                    .expect("Expect display_name")
            );
            assert_eq!(9990, item.price.expect("Expect price"));
            assert_eq!(
                1698149200,
                item.revocation_date
                    .expect("Expect revocation_date")
                    .timestamp()
            );
            let refunds = item
                .refunds
                .as_ref()
                .expect("Expect refunds");
            assert_eq!(1, refunds.len());
            let refund = &refunds[0];
            assert_eq!(Some(5000), refund.refund_amount);
            assert_eq!(
                1698149100,
                refund
                    .refund_date
                    .expect("Expect refundDate")
                    .timestamp()
            );
            assert_eq!(
                Some(AdvancedCommerceRefundReason::FulfillmentIssue),
                refund.refund_reason
            );
            assert_eq!(
                Some(AdvancedCommerceRefundType::Prorated),
                refund.refund_type
            );
            assert_eq!(Some(2), refund.revoked_seat_quantity);
            assert_eq!(
                Some(AdvancedCommerceBundleItem {
                    sku: Some("com.example.sku.bundle.item".to_string()),
                    description: Some("Bundle item".to_string()),
                    display_name: Some("Bundle Item".to_string()),
                    price: Some(4990),
                    tax_code: Some("TAX_CODE_2".to_string()),
                }),
                item.bundle_item
            );
            assert_eq!(
                Some(vec![AdvancedCommercePartner {
                    id: Some("partner-1".to_string()),
                    name: Some("Partner One".to_string()),
                }]),
                item.partners
            );
            assert_eq!(
                Some(vec![
                    AdvancedCommerceSeatPriceTier {
                        maximum_seat_quantity: Some(5),
                        price: Some(9990),
                    },
                    AdvancedCommerceSeatPriceTier {
                        maximum_seat_quantity: None,
                        price: Some(7990),
                    },
                ]),
                item.seat_price_tiers
            );

            assert_eq!(
                BillingPlanType::Monthly,
                transaction
                    .billing_plan_type
                    .expect("Expect billing_plan_type")
            );

            let commitment_info = transaction
                .commitment_info
                .as_ref()
                .expect("Expect commitment_info");
            assert_eq!(
                3,
                commitment_info
                    .billing_period_number
                    .expect("Expect billing_period_number")
            );
            assert_eq!(
                1698150000,
                commitment_info
                    .commitment_expires_date
                    .expect("Expect commitment_expires_date")
                    .timestamp()
            );
            assert_eq!(
                119880,
                commitment_info
                    .commitment_price
                    .expect("Expect commitment_price")
            );
            assert_eq!(
                12,
                commitment_info
                    .total_billing_periods
                    .expect("Expect total_billing_periods")
            );

            let multi_seat_info = transaction
                .multi_seat_info
                .as_ref()
                .expect("Expect multi_seat_info");
            assert_eq!(
                Some(InvitationManagement::Developer),
                multi_seat_info.invitation_management
            );
            let price_tiers = multi_seat_info
                .price_tiers
                .as_ref()
                .expect("Expect price_tiers");
            assert_eq!(2, price_tiers.len());
            assert_eq!(Some(9990), price_tiers[0].price);
            assert_eq!(Some(3), price_tiers[0].quantity);
            assert_eq!(Some(7990), price_tiers[1].price);
            assert_eq!(Some(2), price_tiers[1].quantity);
            assert_eq!(Some(1), multi_seat_info.revoked_seat_quantity);
            assert_eq!(
                Some(AdditionalTransactionReason::SeatAddition),
                transaction.additional_transaction_reason
            );
        }
        Err(err) => panic!("Failed to verify and decode signed transaction: {:?}", err),
    }
}

#[test]
fn test_decoded_payloads_renewal_info_decoding() {
    let signed_renewal_info = create_signed_data_from_json("tests/resources/models/signedRenewalInfo.json");

    let signed_data_verifier = get_default_signed_data_verifier();

    match signed_data_verifier.verify_and_decode_renewal_info(&signed_renewal_info) {
        Ok(renewal_info) => {
            assert_eq!(
                ExpirationIntent::CustomerCancelled,
                renewal_info
                    .expiration_intent
                    .expect("Expect expiration_intent")
            );
            assert_eq!(
                "12345",
                renewal_info
                    .original_transaction_id
                    .as_deref()
                    .expect("Expect original_transaction_id")
            );
            assert_eq!(
                "com.example.product.2",
                renewal_info
                    .auto_renew_product_id
                    .as_deref()
                    .expect("Expect auto_renew_product_id")
            );
            assert_eq!(
                "com.example.product",
                renewal_info
                    .product_id
                    .as_deref()
                    .expect("Expect product_id")
            );
            assert_eq!(
                AutoRenewStatus::On,
                renewal_info
                    .auto_renew_status
                    .expect("Expect auto_renew_status")
            );
            assert!(renewal_info
                .is_in_billing_retry_period
                .unwrap_or_default());
            assert_eq!(
                PriceIncreaseStatus::CustomerHasNotResponded,
                renewal_info
                    .price_increase_status
                    .expect("Expect price_increase_status")
            );
            assert_eq!(
                1698148900,
                renewal_info
                    .grace_period_expires_date
                    .expect("Expect grace_period_expires_date")
                    .timestamp()
            );
            assert_eq!(
                OfferType::PromotionalOffer,
                renewal_info
                    .offer_type
                    .expect("Expect offer_type")
            );
            assert_eq!(
                "abc.123",
                renewal_info
                    .offer_identifier
                    .as_deref()
                    .expect("Expect offer_identifier")
            );
            assert_eq!(
                1698148800,
                renewal_info
                    .signed_date
                    .expect("Expect signed_date")
                    .timestamp()
            );
            assert_eq!(
                Environment::LocalTesting,
                renewal_info
                    .environment
                    .expect("Expect environment")
            );
            assert_eq!(
                1698148800,
                renewal_info
                    .recent_subscription_start_date
                    .expect("Expect recent_subscription_start_date")
                    .timestamp()
            );
            assert_eq!(
                1698148850,
                renewal_info
                    .renewal_date
                    .expect("Expect renewal_date")
                    .timestamp()
            );
            assert_eq!(
                "71134",
                renewal_info
                    .app_transaction_id
                    .expect("Expect app_transaction_id")
                    .to_string()
            );
            assert_eq!(
                "P1Y",
                renewal_info
                    .offer_period
                    .expect("Expect offer_period")
                    .to_string()
            );
            assert_eq!(
                "7e3fb20b-4cdb-47cc-936d-99d65f608138",
                renewal_info
                    .app_account_token
                    .expect("Expect app_account_token")
                    .to_string()
            );
            assert_eq!(
                9990,
                renewal_info
                    .renewal_price
                    .expect("Expect renewal_price")
            );
            assert_eq!(
                "USD",
                renewal_info
                    .currency
                    .as_deref()
                    .expect("Expect currency")
            );
            assert_eq!(
                OfferDiscountType::PayAsYouGo,
                renewal_info
                    .offer_discount_type
                    .expect("Expect offer_discount_type")
            );
            assert_eq!(
                vec!["eligible1".to_string(), "eligible2".to_string()],
                renewal_info
                    .eligible_win_back_offer_ids
                    .clone()
                    .expect("Expect eligible_win_back_offer_ids")
            );

            let ac_info = renewal_info
                .advanced_commerce_info
                .as_ref()
                .expect("Expect advanced_commerce_info");
            assert_eq!(
                "token-abc-123",
                ac_info
                    .consistency_token
                    .as_deref()
                    .expect("Expect consistency_token")
            );
            let descriptors = ac_info
                .descriptors
                .as_ref()
                .expect("Expect descriptors");
            assert_eq!("Premium Plan", descriptors.description);
            assert_eq!("Premium", descriptors.display_name);
            assert_eq!(
                AdvancedCommercePeriod::P1M,
                ac_info
                    .period
                    .clone()
                    .expect("Expect period")
            );
            assert_eq!(
                "ref-12345",
                ac_info
                    .request_reference_id
                    .as_deref()
                    .expect("Expect request_reference_id")
            );
            assert_eq!(
                "TAX_CODE_1",
                ac_info
                    .tax_code
                    .as_deref()
                    .expect("Expect tax_code")
            );
            let items = ac_info
                .items
                .as_ref()
                .expect("Expect items");
            assert_eq!(1, items.len());
            let item = &items[0];
            assert_eq!(
                "com.example.sku.premium",
                item.sku.as_deref().expect("Expect sku")
            );
            assert_eq!(
                "Premium feature",
                item.description
                    .as_deref()
                    .expect("Expect description")
            );
            assert_eq!(
                "Premium Feature",
                item.display_name
                    .as_deref()
                    .expect("Expect display_name")
            );
            assert_eq!(9990, item.price.expect("Expect price"));
            let price_increase_info = item
                .price_increase_info
                .as_ref()
                .expect("Expect price_increase_info");
            assert_eq!(
                vec!["com.example.sku.1".to_string(), "com.example.sku.2".to_string()],
                price_increase_info
                    .dependent_skus
                    .clone()
                    .expect("Expect dependent_skus")
            );
            assert_eq!(
                12990,
                price_increase_info
                    .price
                    .expect("Expect price")
            );
            assert_eq!(
                AdvancedCommercePriceIncreaseInfoStatus::Pending,
                price_increase_info
                    .status
                    .clone()
                    .expect("Expect status")
            );
            assert_eq!(
                Some(AdvancedCommerceBundleItem {
                    sku: Some("com.example.sku.bundle.item".to_string()),
                    description: Some("Bundle item".to_string()),
                    display_name: Some("Bundle Item".to_string()),
                    price: Some(4990),
                    tax_code: Some("TAX_CODE_2".to_string()),
                }),
                item.bundle_item
            );
            assert_eq!(
                Some(vec![AdvancedCommercePartner {
                    id: Some("partner-1".to_string()),
                    name: Some("Partner One".to_string()),
                }]),
                item.partners
            );
            assert_eq!(
                Some(vec![
                    AdvancedCommerceSeatPriceTier {
                        maximum_seat_quantity: Some(5),
                        price: Some(9990),
                    },
                    AdvancedCommerceSeatPriceTier {
                        maximum_seat_quantity: None,
                        price: Some(7990),
                    },
                ]),
                item.seat_renewal_price_tiers
            );

            let commitment_info = renewal_info
                .commitment_info
                .as_ref()
                .expect("Expect commitment_info");
            assert_eq!(
                "com.example.product.commitment",
                commitment_info
                    .commitment_auto_renew_product_id
                    .as_deref()
                    .expect("Expect commitment_auto_renew_product_id")
            );
            assert_eq!(
                AutoRenewStatus::On,
                commitment_info
                    .commitment_auto_renew_status
                    .clone()
                    .expect("Expect commitment_auto_renew_status")
            );
            assert_eq!(
                RenewalBillingPlanType::Monthly,
                commitment_info
                    .commitment_renewal_billing_plan_type
                    .clone()
                    .expect("Expect commitment_renewal_billing_plan_type")
            );
            assert_eq!(
                1698149500,
                commitment_info
                    .commitment_renewal_date
                    .expect("Expect commitment_renewal_date")
                    .timestamp()
            );
            assert_eq!(
                9990,
                commitment_info
                    .commitment_renewal_price
                    .expect("Expect commitment_renewal_price")
            );

            assert_eq!(
                RenewalBillingPlanType::Monthly,
                renewal_info
                    .renewal_billing_plan_type
                    .expect("Expect renewal_billing_plan_type")
            );

            let renewal_price_tiers = renewal_info
                .multi_seat_info
                .as_ref()
                .and_then(|info| info.renewal_price_tiers.as_ref())
                .expect("Expect renewal_price_tiers");
            assert_eq!(2, renewal_price_tiers.len());
            assert_eq!(Some(9990), renewal_price_tiers[0].price);
            assert_eq!(Some(3), renewal_price_tiers[0].quantity);
            assert_eq!(Some(7990), renewal_price_tiers[1].price);
            assert_eq!(Some(1), renewal_price_tiers[1].quantity);
            assert_eq!(Some(4), renewal_info.renewal_quantity);
        }
        Err(err) => panic!("Failed to verify and decode renewal info: {:?}", err),
    }
}

#[test]
fn test_decoded_payloads_notification_decoding() {
    let signed_notification = create_signed_data_from_json("tests/resources/models/signedNotification.json");

    let signed_data_verifier = get_default_signed_data_verifier();

    match signed_data_verifier.verify_and_decode_notification(&signed_notification) {
        Ok(notification) => {
            assert_eq!(
                Some(NotificationTypeV2::Subscribed),
                notification.notification_type
            );
            assert_eq!(
                Subtype::InitialBuy,
                notification
                    .subtype
                    .expect("Expect subtype")
            );
            assert_eq!(
                "002e14d5-51f5-4503-b5a8-c3a1af68eb20",
                notification
                    .notification_uuid
                    .as_deref()
                    .expect("Expect notificationUUID")
            );
            assert_eq!(
                "2.0",
                notification
                    .version
                    .as_deref()
                    .expect("Expect version")
            );
            assert_eq!(
                1698148900,
                notification
                    .signed_date
                    .expect("Expect signed_date")
                    .timestamp()
            );
            assert!(notification.data.is_some());
            assert!(notification.summary.is_none());
            assert!(notification
                .external_purchase_token
                .is_none());

            if let Some(data) = notification.data {
                assert_eq!(
                    Environment::LocalTesting,
                    data.environment
                        .expect("Expect environment")
                );
                assert_eq!(
                    41234,
                    data.app_apple_id
                        .expect("Expect app_apple_id")
                );
                assert_eq!(
                    "com.example",
                    data.bundle_id
                        .as_deref()
                        .expect("Expect bundle_id")
                );
                assert_eq!(
                    "1.2.3",
                    data.bundle_version
                        .as_deref()
                        .expect("Expect bundle_version")
                );
                assert_eq!(
                    "signed_transaction_info_value",
                    data.signed_transaction_info
                        .as_deref()
                        .expect("Expect signed_transaction_info")
                );
                assert_eq!(
                    "signed_renewal_info_value",
                    data.signed_renewal_info
                        .as_deref()
                        .expect("Expect signed_renewal_info")
                );
                assert_eq!(Status::Active, data.status.expect("Expect status"));
                assert!(data
                    .consumption_request_reason
                    .is_none());
            } else {
                panic!("Data field is expected to be present in the notification");
            }
        }
        Err(err) => panic!("Failed to verify and decode notification: {:?}", err),
    }
}

#[test]
fn test_consumption_request_notification_decoding() {
    let signed_notification =
        create_signed_data_from_json("tests/resources/models/signedConsumptionRequestNotification.json");

    let signed_data_verifier = get_default_signed_data_verifier();

    match signed_data_verifier.verify_and_decode_notification(&signed_notification) {
        Ok(notification) => {
            assert_eq!(
                Some(NotificationTypeV2::ConsumptionRequest),
                notification.notification_type
            );
            assert!(notification.subtype.is_none());
            assert_eq!(
                "002e14d5-51f5-4503-b5a8-c3a1af68eb20",
                notification
                    .notification_uuid
                    .as_deref()
                    .expect("Expect notificationUUID")
            );
            assert_eq!("2.0", notification.version.unwrap());
            assert_eq!(
                1698148900,
                notification
                    .signed_date
                    .unwrap()
                    .timestamp()
            );
            assert!(notification.data.is_some());
            assert!(notification.summary.is_none());
            assert!(notification
                .external_purchase_token
                .is_none());

            if let Some(data) = notification.data {
                assert_eq!(Environment::LocalTesting, data.environment.unwrap());
                assert_eq!(41234, data.app_apple_id.unwrap());
                assert_eq!("com.example", data.bundle_id.unwrap());
                assert_eq!("1.2.3", data.bundle_version.unwrap());
                assert_eq!(
                    "signed_transaction_info_value",
                    data.signed_transaction_info.unwrap()
                );
                assert_eq!(
                    "signed_renewal_info_value",
                    data.signed_renewal_info.unwrap()
                );
                assert_eq!(Status::Active, data.status.unwrap());
                assert_eq!(
                    ConsumptionRequestReason::UnintendedPurchase,
                    data.consumption_request_reason.unwrap()
                );
            }
        }
        Err(err) => panic!(
            "Failed to verify and decode consumption request notification: {:?}",
            err
        ),
    }
}

#[test]
fn test_summary_notification_decoding() {
    let signed_summary_notification =
        create_signed_data_from_json("tests/resources/models/signedSummaryNotification.json");

    let signed_data_verifier = get_default_signed_data_verifier();

    match signed_data_verifier.verify_and_decode_notification(&signed_summary_notification) {
        Ok(notification) => {
            assert_eq!(
                Some(NotificationTypeV2::RenewalExtension),
                notification.notification_type
            );
            assert_eq!(
                Subtype::Summary,
                notification
                    .subtype
                    .expect("Expect subtype")
            );
            assert_eq!(
                "002e14d5-51f5-4503-b5a8-c3a1af68eb20",
                notification
                    .notification_uuid
                    .as_deref()
                    .expect("Expect notificationUUID")
            );
            assert_eq!(
                "2.0",
                notification
                    .version
                    .as_deref()
                    .expect("Expect version")
            );
            assert_eq!(
                1698148900,
                notification
                    .signed_date
                    .expect("Expect signed_date")
                    .timestamp()
            );
            assert!(notification.data.is_none());
            assert!(notification.summary.is_some());
            assert!(notification
                .external_purchase_token
                .is_none());

            if let Some(summary) = notification.summary {
                assert_eq!(
                    Environment::LocalTesting,
                    summary
                        .environment
                        .expect("Expect environment")
                );
                assert_eq!(
                    41234,
                    summary
                        .app_apple_id
                        .expect("Expect app_apple_id")
                );
                assert_eq!(
                    "com.example",
                    summary
                        .bundle_id
                        .as_deref()
                        .expect("Expect bundle_id")
                );
                assert_eq!(
                    "com.example.product",
                    summary
                        .product_id
                        .as_deref()
                        .expect("Expect product_id")
                );
                assert_eq!(
                    "efb27071-45a4-4aca-9854-2a1e9146f265",
                    summary
                        .request_identifier
                        .as_deref()
                        .expect("Expect request_identifier")
                );
                assert_eq!(
                    vec!["CAN", "USA", "MEX"],
                    summary
                        .storefront_country_codes
                        .as_deref()
                        .expect("Expect storefront_country_codes")
                );
                assert_eq!(Some(5), summary.succeeded_count);
                assert_eq!(Some(2), summary.failed_count);
            } else {
                panic!("Summary field is expected to be present in the notification");
            }
        }
        Err(err) => panic!(
            "Failed to verify and decode summary notification: {:?}",
            err
        ),
    }
}

#[test]
fn test_xcode_signed_app_transaction() {
    let verifier = get_signed_data_verifier(Environment::Xcode, XCODE_BUNDLE_ID, None);
    let encoded_app_transaction =
        fs::read_to_string("tests/resources/xcode/xcode-signed-app-transaction").expect("Failed to read file");

    if let Ok(app_transaction) = verifier.verify_and_decode_app_transaction(&encoded_app_transaction) {
        assert_eq!(
            XCODE_BUNDLE_ID,
            app_transaction
                .bundle_id
                .as_deref()
                .expect("Expect bundle_id")
        );
        assert_eq!(
            "1",
            app_transaction
                .application_version
                .as_deref()
                .expect("Expect application_version")
        );
        assert_eq!(None, app_transaction.version_external_identifier);
        assert_eq!(
            -62135769600000,
            app_transaction
                .original_purchase_date
                .expect("Expect value")
                .timestamp_millis()
        );
        assert_eq!(
            "1",
            app_transaction
                .original_application_version
                .as_deref()
                .expect("Expect original_application_version")
        );
        assert_eq!(
            "cYUsXc53EbYc0pOeXG5d6/31LGHeVGf84sqSN0OrJi5u/j2H89WWKgS8N0hMsMlf",
            app_transaction
                .device_verification
                .as_deref()
                .expect("Expect device_verification")
        );
        assert_eq!(
            "48c8b92d-ce0d-4229-bedf-e61b4f9cfc92",
            app_transaction
                .device_verification_nonce
                .expect("Expect device_verification_nonce")
                .to_string()
        );
        assert_eq!(None, app_transaction.preorder_date);
        assert_eq!(Environment::Xcode, app_transaction.receipt_type.unwrap());
    } else {
        panic!("Failed to verify and decode app transaction");
    }
}

#[test]
fn test_xcode_signed_transaction() {
    let verifier = get_signed_data_verifier(Environment::Xcode, XCODE_BUNDLE_ID, None);
    let encoded_app_transaction =
        fs::read_to_string("tests/resources/xcode/xcode-signed-transaction").expect("Failed to read file");

    if let Ok(transaction) = verifier.verify_and_decode_signed_transaction(&encoded_app_transaction) {
        assert_eq!(
            "0",
            transaction
                .original_transaction_id
                .as_deref()
                .expect("Expect original_transaction_id")
        );
        assert_eq!(
            "0",
            transaction
                .transaction_id
                .as_deref()
                .expect("Expect transaction_id")
        );
        assert_eq!(
            "0",
            transaction
                .web_order_line_item_id
                .as_deref()
                .expect("Expect web_order_line_item_id")
        );
        assert_eq!(
            XCODE_BUNDLE_ID,
            transaction
                .bundle_id
                .as_deref()
                .expect("Expect bundle_id")
        );
        assert_eq!(
            "pass.premium",
            transaction
                .product_id
                .as_deref()
                .expect("Expect product_id")
        );
        assert_eq!(
            "6F3A93AB",
            transaction
                .subscription_group_identifier
                .as_deref()
                .expect("Expect subscription_group_identifier")
        );
        assert_eq!(
            1697679936049,
            transaction
                .purchase_date
                .unwrap()
                .timestamp_millis()
        );
        assert_eq!(
            1697679936049,
            transaction
                .original_purchase_date
                .unwrap()
                .timestamp_millis()
        );
        assert_eq!(
            1700358336049,
            transaction
                .expires_date
                .unwrap()
                .timestamp_millis()
        );
        assert_eq!(
            1,
            transaction
                .quantity
                .expect("Expect quantity")
        );
        assert_eq!(
            ProductType::AutoRenewableSubscription,
            transaction.r#type.expect("Expect type")
        );
        assert_eq!(None, transaction.app_account_token);
        assert_eq!(
            InAppOwnershipType::Purchased,
            transaction
                .in_app_ownership_type
                .expect("Expect in_app_ownership_type")
        );
        assert_eq!(
            1697679936056,
            transaction
                .signed_date
                .unwrap()
                .timestamp_millis()
        );
        assert_eq!(None, transaction.revocation_reason);
        assert_eq!(None, transaction.revocation_date);
        assert!(!transaction.is_upgraded.unwrap_or(false));
        assert_eq!(
            OfferType::IntroductoryOffer,
            transaction
                .offer_type
                .expect("Expect offer_type")
        );
        assert_eq!(None, transaction.offer_identifier);
        assert_eq!(
            Environment::Xcode,
            transaction
                .environment
                .expect("Expect environment")
        );
        assert_eq!(
            "USA",
            transaction
                .storefront
                .expect("Expect storefront")
        );
        assert_eq!(
            "143441",
            transaction
                .storefront_id
                .as_deref()
                .expect("Expect storefront_id")
        );
        assert_eq!(
            TransactionReason::Purchase,
            transaction
                .transaction_reason
                .expect("Expect transaction_reason")
        );
    } else {
        panic!("Failed to verify and decode signed transaction");
    }
}

#[test]
fn test_xcode_signed_renewal_info() {
    let verifier = get_signed_data_verifier(Environment::Xcode, XCODE_BUNDLE_ID, None);
    let encoded_renewal_info =
        fs::read_to_string("tests/resources/xcode/xcode-signed-renewal-info").expect("Failed to read file");

    if let Ok(renewal_info) = verifier.verify_and_decode_renewal_info(&encoded_renewal_info) {
        assert_eq!(None, renewal_info.expiration_intent);
        assert_eq!(
            "0",
            renewal_info
                .original_transaction_id
                .as_deref()
                .expect("Expect original_transaction_id")
        );
        assert_eq!(
            "pass.premium",
            renewal_info
                .auto_renew_product_id
                .as_deref()
                .expect("Expect auto_renew_product_id")
        );
        assert_eq!(
            "pass.premium",
            renewal_info
                .product_id
                .as_deref()
                .expect("Expect product_id")
        );
        assert_eq!(
            AutoRenewStatus::On,
            renewal_info
                .auto_renew_status
                .expect("Expect auto_renew_status")
        );
        assert_eq!(None, renewal_info.is_in_billing_retry_period);
        assert_eq!(None, renewal_info.price_increase_status);
        assert_eq!(None, renewal_info.grace_period_expires_date);
        assert_eq!(None, renewal_info.offer_type);
        assert_eq!(None, renewal_info.offer_identifier);
        assert_eq!(
            1697679936711,
            renewal_info
                .signed_date
                .unwrap()
                .timestamp_millis()
        );
        assert_eq!(
            Environment::Xcode,
            renewal_info
                .environment
                .expect("Expect environment")
        );
        assert_eq!(
            1697679936049,
            renewal_info
                .recent_subscription_start_date
                .unwrap()
                .timestamp_millis()
        );
        assert_eq!(
            1700358336049,
            renewal_info
                .renewal_date
                .unwrap()
                .timestamp_millis()
        );
    } else {
        panic!("Failed to verify and decode signed renewal info");
    }
}

#[test]
fn test_xcode_signed_app_transaction_with_production_environment() {
    let verifier = get_signed_data_verifier(Environment::Production, XCODE_BUNDLE_ID, None);
    let encoded_app_transaction =
        fs::read_to_string("tests/resources/xcode/xcode-signed-app-transaction").expect("Failed to read file");

    if verifier
        .verify_and_decode_app_transaction(&encoded_app_transaction)
        .is_err()
    {
        return;
    }
    panic!("Expected VerificationException, but no exception was raised");
}

fn get_default_signed_data_verifier() -> SignedDataVerifier {
    get_signed_data_verifier(Environment::LocalTesting, "com.example", None)
}

fn create_signed_data_from_json(path: &str) -> String {
    let json_payload = fs::read_to_string(path).expect("Failed to read JSON file");
    let json: Map<String, Value> = serde_json::from_str(json_payload.as_str()).expect("Expect JSON");

    let private_key_pem = include_str!("resources/certs/testSigningKey.p8");
    let key = CryptoProvider::default_provider()
        .p256_signing
        .private_key(private_key_pem)
        .expect("Failed to load test key");

    let header = serde_json::json!({ "alg": "ES256", "typ": "JWT" });
    let encoded_header = jws::b64url_encode(&serde_json::to_vec(&header).expect("Expect header JSON"));
    let encoded_payload = jws::b64url_encode(&serde_json::to_vec(&json).expect("Expect payload JSON"));
    let signing_input = format!("{encoded_header}.{encoded_payload}");

    let (raw, _) = key
        .signature(signing_input.as_bytes())
        .expect("Failed to sign payload");

    jws::encode_compact(&encoded_header, &encoded_payload, &raw)
}

#[test]
fn test_realtime_request_decoding() {
    let signed_realtime_request = create_signed_data_from_json("tests/resources/models/decodedRealtimeRequest.json");

    let signed_data_verifier = get_signed_data_verifier(Environment::LocalTesting, XCODE_BUNDLE_ID, Some(531412));

    match signed_data_verifier.verify_and_decode_realtime_request(&signed_realtime_request) {
        Ok(request) => {
            assert_eq!("99371282", request.original_transaction_id);
            assert_eq!(531412, request.app_apple_id);
            assert_eq!("com.example.product", request.product_id);
            assert_eq!("en-US", request.user_locale);
            assert_eq!(
                uuid::Uuid::parse_str("3db5c98d-8acf-4e29-831e-8e1f82f9f6e9").unwrap(),
                request.request_identifier
            );
            assert_eq!(Environment::LocalTesting, request.environment);
            assert_eq!(1698148900, request.signed_date.timestamp());
        }
        Err(err) => panic!("Failed to verify and decode realtime request: {:?}", err),
    }
}

#[test]
fn test_transaction_with_revocation_decoding() {
    let signed_transaction =
        create_signed_data_from_json("tests/resources/models/signedTransactionWithRevocation.json");

    let signed_data_verifier = get_default_signed_data_verifier();

    match signed_data_verifier.verify_and_decode_signed_transaction(&signed_transaction) {
        Ok(transaction) => {
            assert_eq!(
                "12345",
                transaction
                    .original_transaction_id
                    .as_deref()
                    .expect("Expect original_transaction_id")
            );
            assert_eq!(
                "23456",
                transaction
                    .transaction_id
                    .as_deref()
                    .expect("Expect transaction_id")
            );
            assert_eq!(
                "34343",
                transaction
                    .web_order_line_item_id
                    .as_deref()
                    .expect("Expect web_order_line_item_id")
            );
            assert_eq!(
                "com.example",
                transaction
                    .bundle_id
                    .as_deref()
                    .expect("Expect bundle_id")
            );
            assert_eq!(
                "com.example.product",
                transaction
                    .product_id
                    .as_deref()
                    .expect("Expect product_id")
            );
            assert_eq!(
                "55555",
                transaction
                    .subscription_group_identifier
                    .as_deref()
                    .expect("Expect subscription_group_identifier")
            );
            assert_eq!(
                1698148800,
                transaction
                    .original_purchase_date
                    .expect("Expect original_purchase_date")
                    .timestamp()
            );
            assert_eq!(
                1698148900,
                transaction
                    .purchase_date
                    .expect("Expect purchase_date")
                    .timestamp()
            );
            assert_eq!(
                1698148950,
                transaction
                    .revocation_date
                    .expect("Expect revocation_date")
                    .timestamp()
            );
            assert_eq!(
                1698149000,
                transaction
                    .expires_date
                    .expect("Expect expires_date")
                    .timestamp()
            );
            assert_eq!(
                1,
                transaction
                    .quantity
                    .expect("Expect quantity")
            );
            assert_eq!(
                ProductType::AutoRenewableSubscription,
                transaction.r#type.expect("Expect type")
            );
            assert_eq!(
                "7e3fb20b-4cdb-47cc-936d-99d65f608138",
                transaction
                    .app_account_token
                    .expect("Expect app_account_token")
                    .to_string()
            );
            assert_eq!(
                InAppOwnershipType::Purchased,
                transaction
                    .in_app_ownership_type
                    .expect("Expect in_app_ownership_type")
            );
            assert_eq!(
                1698148900,
                transaction
                    .signed_date
                    .expect("Expect signed_date")
                    .timestamp()
            );
            assert_eq!(
                RevocationReason::RefundedDueToIssue,
                transaction
                    .revocation_reason
                    .expect("Expect revocation_reason")
            );
            assert_eq!(
                "abc.123",
                transaction
                    .offer_identifier
                    .as_deref()
                    .expect("Expect offer_identifier")
            );
            assert!(transaction
                .is_upgraded
                .unwrap_or_default());
            assert_eq!(
                OfferType::IntroductoryOffer,
                transaction
                    .offer_type
                    .expect("Expect offer_type")
            );
            assert_eq!(
                "USA",
                transaction
                    .storefront
                    .as_deref()
                    .expect("Expect storefront")
            );
            assert_eq!(
                "143441",
                transaction
                    .storefront_id
                    .as_deref()
                    .expect("Expect storefront_id")
            );
            assert_eq!(
                TransactionReason::Purchase,
                transaction
                    .transaction_reason
                    .expect("Expect transaction_reason")
            );
            assert_eq!(
                Environment::LocalTesting,
                transaction
                    .environment
                    .expect("Expect environment")
            );
            assert_eq!(10990, transaction.price.expect("Expect price"));
            assert_eq!(
                "USD",
                transaction
                    .currency
                    .as_deref()
                    .expect("Expect currency")
            );
            assert_eq!(
                OfferDiscountType::PayAsYouGo,
                transaction
                    .offer_discount_type
                    .expect("Expect offer_discount_type")
            );
            assert_eq!(
                "71134",
                transaction
                    .app_transaction_id
                    .expect("Expect app_transaction_id")
                    .to_string()
            );
            assert_eq!(
                "P1Y",
                transaction
                    .offer_period
                    .expect("Expect offer_period")
                    .to_string()
            );
            assert_eq!(
                RevocationType::RefundProrated,
                transaction
                    .revocation_type
                    .expect("Expect revocation_type")
            );
            assert_eq!(
                50000,
                transaction
                    .revocation_percentage
                    .expect("Expect revocation_percentage")
            );
        }
        Err(err) => panic!("Failed to verify and decode signed transaction: {:?}", err),
    }
}

#[test]
fn test_rescind_consent_notification_decoding() {
    let signed_notification =
        create_signed_data_from_json("tests/resources/models/signedRescindConsentNotification.json");

    let signed_data_verifier = get_default_signed_data_verifier();

    match signed_data_verifier.verify_and_decode_notification(&signed_notification) {
        Ok(notification) => {
            assert_eq!(
                Some(NotificationTypeV2::RescindConsent),
                notification.notification_type
            );
            assert!(notification.subtype.is_none());
            assert_eq!(
                "002e14d5-51f5-4503-b5a8-c3a1af68eb20",
                notification
                    .notification_uuid
                    .as_deref()
                    .expect("Expect notificationUUID")
            );
            assert_eq!("2.0", notification.version.unwrap());
            assert_eq!(
                1698148900,
                notification
                    .signed_date
                    .unwrap()
                    .timestamp()
            );
            assert!(notification.data.is_none());
            assert!(notification.summary.is_none());
            assert!(notification
                .external_purchase_token
                .is_none());
            assert!(notification.app_data.is_some());

            if let Some(app_data) = notification.app_data {
                assert_eq!(
                    Environment::LocalTesting,
                    app_data
                        .environment
                        .expect("Expect environment")
                );
                assert_eq!(
                    41234,
                    app_data
                        .app_apple_id
                        .expect("Expect app_apple_id")
                );
                assert_eq!(
                    "com.example",
                    app_data
                        .bundle_id
                        .as_deref()
                        .expect("Expect bundle_id")
                );
                assert_eq!(
                    "signed_app_transaction_info_value",
                    app_data
                        .signed_app_transaction_info
                        .as_deref()
                        .expect("Expect signed_app_transaction_info")
                );
            } else {
                panic!("AppData field is expected to be present in the notification");
            }
        }
        Err(err) => panic!(
            "Failed to verify and decode rescind consent notification: {:?}",
            err
        ),
    }
}

#[test]
fn test_unclaim_seats_notification_decoding() {
    let signed_notification =
        create_signed_data_from_json("tests/resources/models/signedUnclaimSeatsNotification.json");

    let notification = get_default_signed_data_verifier()
        .verify_and_decode_notification(&signed_notification)
        .expect("Failed to verify and decode unclaim seats notification");

    assert_eq!(
        Some(NotificationTypeV2::UnclaimSeats),
        notification.notification_type
    );
    assert!(notification.subtype.is_none());
    assert_eq!(
        Some("3e7d9a4c-0b6f-4c9b-9a4e-6d2f1c8b5a70"),
        notification
            .notification_uuid
            .as_deref()
    );
    assert_eq!(Some("2.0"), notification.version.as_deref());
    assert_eq!(
        1698148900,
        notification
            .signed_date
            .unwrap()
            .timestamp()
    );
    assert!(notification.data.is_none());
    assert!(notification.summary.is_none());
    assert!(notification
        .external_purchase_token
        .is_none());
    assert!(notification.app_data.is_none());

    assert_eq!(
        Some(UnclaimInfo {
            app_apple_id: Some(41234),
            bundle_id: Some("com.example".to_string()),
            environment: Some(Environment::LocalTesting),
            original_transaction_id: Some("12345".to_string()),
            unclaim_seat_ids: Some(vec![
                Uuid::parse_str("8a1f3c2e-5b7d-4e9a-b6c4-2d8f0e1a3b5c").unwrap(),
                Uuid::parse_str("c4e6a8b0-2d4f-4a6c-8e0b-1a3c5e7f9b2d").unwrap(),
            ]),
        }),
        notification.unclaim_info
    );
}

#[test]
fn test_app_data() {
    let json = fs::read_to_string("tests/resources/models/appData.json").expect("Failed to read file");

    let app_data: AppData = serde_json::from_str(&json).expect("Failed to decode AppData");

    assert_eq!(
        987654321,
        app_data
            .app_apple_id
            .expect("Expect app_apple_id")
    );
    assert_eq!(
        "com.example",
        app_data
            .bundle_id
            .as_deref()
            .expect("Expect bundle_id")
    );
    assert_eq!(
        Environment::Sandbox,
        app_data
            .environment
            .expect("Expect environment")
    );
    assert_eq!(
        "signed-app-transaction-info",
        app_data
            .signed_app_transaction_info
            .as_deref()
            .expect("Expect signed_app_transaction_info")
    );
}

#[test]
fn test_jws_transaction_decoded_payload_with_commitment_info() {
    let fixture = fs::read_to_string("tests/resources/models/signedTransaction.json").expect("Failed to read fixture");
    let payload: JWSTransactionDecodedPayload =
        serde_json::from_str(&fixture).expect("Expect JWSTransactionDecodedPayload");

    assert_eq!(payload.billing_plan_type, Some(BillingPlanType::Monthly));

    let commitment = payload
        .commitment_info
        .expect("Expect commitment_info");
    assert_eq!(commitment.billing_period_number, Some(3));
    assert_eq!(commitment.total_billing_periods, Some(12));
    assert_eq!(commitment.commitment_price, Some(119880));
    assert!(commitment
        .commitment_expires_date
        .is_some());
}

#[test]
fn test_jws_renewal_info_decoded_payload_with_commitment_info() {
    let fixture = fs::read_to_string("tests/resources/models/signedRenewalInfo.json").expect("Failed to read fixture");
    let payload: JWSRenewalInfoDecodedPayload =
        serde_json::from_str(&fixture).expect("Expect JWSRenewalInfoDecodedPayload");

    assert_eq!(
        payload.renewal_billing_plan_type,
        Some(RenewalBillingPlanType::Monthly)
    );

    let commitment = payload
        .commitment_info
        .expect("Expect commitment_info");
    assert_eq!(
        commitment.commitment_auto_renew_product_id,
        Some("com.example.product.commitment".to_string())
    );
    assert_eq!(
        commitment.commitment_renewal_billing_plan_type,
        Some(RenewalBillingPlanType::Monthly)
    );
    assert_eq!(commitment.commitment_renewal_price, Some(9990));
    assert!(commitment
        .commitment_renewal_date
        .is_some());
}

#[test]
fn test_jws_transaction_decoded_payload_backwards_compatible_without_commitment() {
    let json = r#"{
        "transactionId": "12345",
        "originalTransactionId": "orig123",
        "bundleId": "com.example",
        "productId": "product1",
        "purchaseDate": 1698148900000,
        "environment": "Production",
        "type": "Auto-Renewable Subscription"
    }"#;
    let payload: JWSTransactionDecodedPayload =
        serde_json::from_str(json).expect("Expect JWSTransactionDecodedPayload");

    assert!(payload.billing_plan_type.is_none());
    assert!(payload.commitment_info.is_none());
}

#[test]
fn test_backward_compatibility_notification_without_commitment_fields() {
    // The ASSN v2 outer envelope (notificationType/subtype/data/summary) carries no
    // commitment fields of its own -- those live one level down, inside the inner
    // signedTransactionInfo / signedRenewalInfo JWS strings referenced by `data`,
    // covered by test_jws_transaction_decoded_payload_with_commitment_info and
    // test_jws_renewal_info_decoded_payload_with_commitment_info above. This test just
    // confirms a notification payload with no commitment-related content anywhere
    // still verifies and decodes cleanly.
    let signed_notification = create_signed_data_from_json("tests/resources/models/signedNotification.json");
    let verifier = get_default_signed_data_verifier();

    let notification = verifier
        .verify_and_decode_notification(&signed_notification)
        .expect("Expected notification to verify and decode successfully");

    assert_eq!(
        Some(NotificationTypeV2::Subscribed),
        notification.notification_type
    );
    assert_eq!(
        "002e14d5-51f5-4503-b5a8-c3a1af68eb20",
        notification
            .notification_uuid
            .as_deref()
            .expect("Expect notificationUUID")
    );
}
