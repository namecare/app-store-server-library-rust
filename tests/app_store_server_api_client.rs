#![allow(deprecated)]

mod common;
use std::collections::HashMap;
use std::fs;

use app_store_server_library::api_client::error::ConfigurationError;
use app_store_server_library::app_store_server_api_client::{
    ApiErrorCode, AppStoreServerApiClient, GetTransactionHistoryVersion,
};
use app_store_server_library::models::account_tenure::AccountTenure;
use app_store_server_library::models::app_store_environment::Environment;
use app_store_server_library::models::associate_seat_request::AssociateSeatRequest;
use app_store_server_library::models::bullet_point::BulletPoint;
use app_store_server_library::models::claim_seat_request::ClaimSeatRequest;
use app_store_server_library::models::consumption_request::ConsumptionRequest;
use app_store_server_library::models::consumption_request_v1::ConsumptionRequestV1;
use app_store_server_library::models::consumption_status::ConsumptionStatus;
use app_store_server_library::models::default_configuration_request::DefaultConfigurationRequest;
use app_store_server_library::models::delivery_status::DeliveryStatus;
use app_store_server_library::models::delivery_status_v1::DeliveryStatusV1;
use app_store_server_library::models::extend_reason_code::ExtendReasonCode;
use app_store_server_library::models::extend_renewal_date_request::ExtendRenewalDateRequest;
use app_store_server_library::models::group_type::GroupType;
use app_store_server_library::models::header_position::HeaderPosition;
use app_store_server_library::models::image_size::ImageSize;
use app_store_server_library::models::image_state::ImageState;
use app_store_server_library::models::in_app_ownership_type::InAppOwnershipType;
use app_store_server_library::models::last_transactions_item::LastTransactionsItem;
use app_store_server_library::models::lifetime_dollars_purchased::LifetimeDollarsPurchased;
use app_store_server_library::models::lifetime_dollars_refunded::LifetimeDollarsRefunded;
use app_store_server_library::models::mass_extend_renewal_date_request::MassExtendRenewalDateRequest;
use app_store_server_library::models::message_state::MessageState;
use app_store_server_library::models::notification_history_request::NotificationHistoryRequest;
use app_store_server_library::models::notification_history_response_item::NotificationHistoryResponseItem;
use app_store_server_library::models::notification_type_v2::NotificationTypeV2;
use app_store_server_library::models::order_lookup_status::OrderLookupStatus;
use app_store_server_library::models::performance_test_request::PerformanceTestRequest;
use app_store_server_library::models::performance_test_status::PerformanceTestStatus;
use app_store_server_library::models::platform::Platform;
use app_store_server_library::models::play_time::PlayTime;
use app_store_server_library::models::realtime_url_request::RealtimeUrlRequest;
use app_store_server_library::models::refund_preference::RefundPreference;
use app_store_server_library::models::refund_preference_v1::RefundPreferenceV1;
use app_store_server_library::models::role::Role;
use app_store_server_library::models::send_attempt_item::SendAttemptItem;
use app_store_server_library::models::send_attempt_result::SendAttemptResult;
use app_store_server_library::models::status::Status;
use app_store_server_library::models::subscription_group_identifier_item::SubscriptionGroupIdentifierItem;
use app_store_server_library::models::subtype::Subtype;
use app_store_server_library::models::transaction_history_request::{Order, ProductType, TransactionHistoryRequest};
use app_store_server_library::models::update_app_account_token_request::UpdateAppAccountTokenRequest;
use app_store_server_library::models::upload_message_image::UploadMessageImage;
use app_store_server_library::models::upload_message_request_body::UploadMessageRequestBody;
use app_store_server_library::models::user_status::UserStatus;
use base64::prelude::BASE64_STANDARD_NO_PAD;
use base64::Engine;
use chrono::DateTime;
use common::transport_mock::{MockTransport, RequestVerifier};
use http::{Method, StatusCode};
use serde_json::Value;
use uuid::Uuid;

#[tokio::test]
async fn test_extend_renewal_date_for_all_active_subscribers() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/extendRenewalDateForAllActiveSubscribersResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::POST, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/subscriptions/extend/mass",
                req.uri().to_string()
            );

            let decoded_json: HashMap<&str, Value> = serde_json::from_slice(body).unwrap();
            assert_eq!(
                45,
                decoded_json
                    .get("extendByDays")
                    .unwrap()
                    .as_u64()
                    .unwrap()
            );
            assert_eq!(
                1,
                decoded_json
                    .get("extendReasonCode")
                    .unwrap()
                    .as_u64()
                    .unwrap()
            );
            assert_eq!(
                "fdf964a4-233b-486c-aac1-97d8d52688ac",
                decoded_json
                    .get("requestIdentifier")
                    .unwrap()
                    .as_str()
                    .unwrap()
            );
            assert_eq!(
                vec!["USA", "MEX"],
                decoded_json
                    .get("storefrontCountryCodes")
                    .unwrap()
                    .as_array()
                    .unwrap()
                    .to_vec()
            );
            assert_eq!(
                "com.example.productId",
                decoded_json
                    .get("productId")
                    .unwrap()
                    .as_str()
                    .unwrap()
            );
        })),
    );

    let dto = MassExtendRenewalDateRequest {
        extend_by_days: 45,
        extend_reason_code: ExtendReasonCode::CustomerSatisfaction,
        request_identifier: "fdf964a4-233b-486c-aac1-97d8d52688ac".to_string(),
        storefront_country_codes: Some(vec!["USA".to_string(), "MEX".to_string()]),
        product_id: "com.example.productId".to_string(),
    };

    let response = client
        .extend_renewal_date_for_all_active_subscribers(&dto)
        .await
        .unwrap();
    assert_eq!(
        "758883e8-151b-47b7-abd0-60c4d804c2f5",
        response
            .request_identifier
            .unwrap()
            .as_str()
    );
}

#[tokio::test]
async fn test_extend_subscription_renewal_date() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/extendSubscriptionRenewalDateResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::PUT, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/subscriptions/extend/4124214",
                req.uri().to_string()
            );

            let decoded_json: HashMap<&str, Value> = serde_json::from_slice(body).unwrap();
            assert_eq!(
                45,
                decoded_json
                    .get("extendByDays")
                    .unwrap()
                    .as_u64()
                    .unwrap()
            );
            assert_eq!(
                1,
                decoded_json
                    .get("extendReasonCode")
                    .unwrap()
                    .as_u64()
                    .unwrap()
            );
            assert_eq!(
                "fdf964a4-233b-486c-aac1-97d8d52688ac",
                decoded_json
                    .get("requestIdentifier")
                    .unwrap()
                    .as_str()
                    .unwrap()
            );
        })),
    );

    let extend_renewal_date_request = ExtendRenewalDateRequest {
        extend_by_days: 45,
        extend_reason_code: ExtendReasonCode::CustomerSatisfaction,
        request_identifier: "fdf964a4-233b-486c-aac1-97d8d52688ac".to_string(),
    };

    let response = client
        .extend_subscription_renewal_date("4124214", &extend_renewal_date_request)
        .await
        .unwrap();
    assert_eq!(
        "2312412",
        response
            .original_transaction_id
            .unwrap()
            .as_str()
    );
    assert_eq!(
        "9993",
        response
            .web_order_line_item_id
            .unwrap()
            .as_str()
    );
    assert!(response.success.unwrap());
    assert_eq!(
        1698148900,
        response
            .effective_date
            .unwrap()
            .timestamp()
    );
}

#[tokio::test]
async fn test_get_all_subscription_statuses() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/getAllSubscriptionStatusesResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::GET, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/subscriptions/4321?status=2&status=1",
                req.uri().to_string()
            );
            assert!(body.is_empty(), "GET request should have empty body");
        })),
    );

    let statuses = vec![Status::Expired, Status::Active];
    let response = client
        .get_all_subscription_statuses("4321", Some(&statuses))
        .await
        .unwrap();

    assert_eq!(Environment::LocalTesting, response.environment.unwrap());
    assert_eq!(
        "com.example",
        response
            .bundle_id
            .as_deref()
            .expect("Expect bundle_id")
    );
    assert_eq!(5454545, response.app_apple_id.unwrap());

    let item = SubscriptionGroupIdentifierItem {
        subscription_group_identifier: Some("sub_group_one".to_string()),
        last_transactions: Some(vec![
            LastTransactionsItem {
                status: Status::Active.into(),
                original_transaction_id: "3749183".to_string().into(),
                signed_transaction_info: "signed_transaction_one"
                    .to_string()
                    .into(),
                signed_renewal_info: "signed_renewal_one".to_string().into(),
            },
            LastTransactionsItem {
                status: Status::Revoked.into(),
                original_transaction_id: "5314314134".to_string().into(),
                signed_transaction_info: "signed_transaction_two"
                    .to_string()
                    .into(),
                signed_renewal_info: "signed_renewal_two".to_string().into(),
            },
        ]),
    };

    let second_item = SubscriptionGroupIdentifierItem {
        subscription_group_identifier: "sub_group_two".to_string().into(),
        last_transactions: vec![LastTransactionsItem {
            status: Status::Expired.into(),
            original_transaction_id: "3413453".to_string().into(),
            signed_transaction_info: "signed_transaction_three"
                .to_string()
                .into(),
            signed_renewal_info: "signed_renewal_three"
                .to_string()
                .into(),
        }]
        .into(),
    };

    assert_eq!(Some(vec![item, second_item]), response.data);
}

#[tokio::test]
async fn test_get_refund_history() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/getRefundHistoryResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::GET, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v2/refund/lookup/555555?revision=revision_input",
                req.uri().to_string()
            );
            assert!(body.is_empty(), "GET request should have empty body");
        })),
    );

    let response = client
        .get_refund_history("555555", "revision_input")
        .await
        .unwrap();

    assert_eq!(
        vec!["signed_transaction_one", "signed_transaction_two"],
        response
            .signed_transactions
            .as_deref()
            .expect("Expect signed_transactions")
    );
    assert_eq!(
        "revision_output",
        response
            .revision
            .as_deref()
            .expect("Expect revision")
    );
    assert_eq!(Some(true), response.has_more);
}

#[tokio::test]
async fn test_get_status_of_subscription_renewal_date_extensions() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/getStatusOfSubscriptionRenewalDateExtensionsResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::GET, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/subscriptions/extend/mass/20fba8a0-2b80-4a7d-a17f-85c1854727f8/com.example.product",
                req.uri().to_string()
            );
            assert!(body.is_empty(), "GET request should have empty body");
        })),
    );

    let response = client
        .get_status_of_subscription_renewal_date_extensions(
            "com.example.product",
            "20fba8a0-2b80-4a7d-a17f-85c1854727f8",
        )
        .await
        .unwrap();

    assert_eq!(
        "20fba8a0-2b80-4a7d-a17f-85c1854727f8",
        response
            .request_identifier
            .unwrap()
            .as_str()
    );
    assert!(response.complete.unwrap());
    assert_eq!(
        1698148900,
        response
            .complete_date
            .unwrap()
            .timestamp()
    );
    assert_eq!(30, response.succeeded_count.unwrap());
    assert_eq!(2, response.failed_count.unwrap());
}

#[tokio::test]
async fn test_get_test_notification_status() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/getTestNotificationStatusResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::GET, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/notifications/test/8cd2974c-f905-492a-bf9a-b2f47c791d19",
                req.uri().to_string()
            );
            assert!(body.is_empty(), "GET request should have empty body");
        })),
    );

    let response = client
        .get_test_notification_status("8cd2974c-f905-492a-bf9a-b2f47c791d19")
        .await
        .unwrap();
    assert_eq!("signed_payload", response.signed_payload.unwrap());

    let send_attempt_items = vec![
        SendAttemptItem {
            attempt_date: DateTime::from_timestamp(1698148900, 0),
            send_attempt_result: SendAttemptResult::NoResponse.into(),
        },
        SendAttemptItem {
            attempt_date: DateTime::from_timestamp(1698148950, 0),
            send_attempt_result: SendAttemptResult::Success.into(),
        },
    ];
    assert_eq!(send_attempt_items, response.send_attempts.unwrap());
}

#[tokio::test]
async fn test_get_notification_history() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/getNotificationHistoryResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::POST, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/notifications/history?paginationToken=a036bc0e-52b8-4bee-82fc-8c24cb6715d6",
                req.uri().to_string()
            );

            let decoded_json: HashMap<&str, Value> = serde_json::from_slice(body).unwrap();
            assert_eq!(
                1698148900000,
                decoded_json["startDate"]
                    .as_i64()
                    .unwrap()
            );
            assert_eq!(
                1698148950000,
                decoded_json["endDate"]
                    .as_i64()
                    .unwrap()
            );
            assert_eq!(
                "SUBSCRIBED",
                decoded_json["notificationType"]
                    .as_str()
                    .unwrap()
            );
            assert_eq!(
                "INITIAL_BUY",
                decoded_json["notificationSubtype"]
                    .as_str()
                    .unwrap()
            );
            assert_eq!(
                "999733843",
                decoded_json["transactionId"]
                    .as_str()
                    .unwrap()
            );
            assert!(decoded_json["onlyFailures"]
                .as_bool()
                .unwrap());
        })),
    );

    let notification_history_request = NotificationHistoryRequest {
        start_date: DateTime::from_timestamp(1698148900, 0).unwrap(),
        end_date: DateTime::from_timestamp(1698148950, 0).unwrap(),
        notification_type: NotificationTypeV2::Subscribed.into(),
        notification_subtype: Subtype::InitialBuy.into(),
        transaction_id: "999733843".to_string().into(),
        only_failures: true.into(),
    };

    let response = client
        .get_notification_history(
            "a036bc0e-52b8-4bee-82fc-8c24cb6715d6",
            &notification_history_request,
        )
        .await
        .unwrap();
    assert_eq!(
        "57715481-805a-4283-8499-1c19b5d6b20a",
        response.pagination_token.unwrap()
    );
    assert!(response.has_more.unwrap());

    let expected_notification_history = vec![
        NotificationHistoryResponseItem {
            signed_payload: "signed_payload_one".to_string().into(),
            send_attempts: vec![
                SendAttemptItem {
                    attempt_date: DateTime::from_timestamp(1698148900, 0),
                    send_attempt_result: SendAttemptResult::NoResponse.into(),
                },
                SendAttemptItem {
                    attempt_date: DateTime::from_timestamp(1698148950, 0),
                    send_attempt_result: SendAttemptResult::Success.into(),
                },
            ]
            .into(),
        },
        NotificationHistoryResponseItem {
            signed_payload: "signed_payload_two".to_string().into(),
            send_attempts: vec![SendAttemptItem {
                attempt_date: DateTime::from_timestamp(1698148800, 0),
                send_attempt_result: SendAttemptResult::CircularRedirect.into(),
            }]
            .into(),
        },
    ];
    assert_eq!(
        expected_notification_history,
        response.notification_history.unwrap()
    );
}

#[tokio::test]
async fn test_get_transaction_history_v1() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/transactionHistoryResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::GET, req.method());
            assert_eq!("/inApps/v1/history/1234", req.uri().path());
            assert!(body.is_empty(), "GET request should have empty body");
        })),
    );

    let request = TransactionHistoryRequest {
        start_date: DateTime::from_timestamp(123, 455000000),
        end_date: DateTime::from_timestamp(123, 456000000),
        product_ids: Some(vec![
            "com.example.1".to_string(),
            "com.example.2".to_string(),
        ]),
        product_types: Some(vec![ProductType::Consumable, ProductType::AutoRenewable]),
        sort: Some(Order::Ascending),
        subscription_group_identifiers: Some(vec![
            "sub_group_id".to_string(),
            "sub_group_id_2".to_string(),
        ]),
        in_app_ownership_type: Some(InAppOwnershipType::FamilyShared),
        revoked: Some(false),
    };

    let response = client
        .get_transaction_history_v1("1234", Some("revision_input"), request)
        .await
        .unwrap();

    assert_eq!("revision_output", response.revision.unwrap());
    assert_eq!(response.has_more, Some(true));
    assert_eq!("com.example", response.bundle_id.unwrap().as_str());
    assert_eq!(323232, response.app_apple_id.unwrap());
    assert_eq!(Environment::LocalTesting, response.environment.unwrap());
    assert_eq!(
        vec!["signed_transaction_value", "signed_transaction_value2"],
        response.signed_transactions.unwrap()
    );
}

#[tokio::test]
async fn test_get_transaction_history_v2() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/transactionHistoryResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::GET, req.method());
            let url = req.uri();
            assert_eq!("/inApps/v2/history/1234", url.path());

            let query = url.query().unwrap_or("");
            let params: HashMap<String, Vec<String>> = query
                .split('&')
                .filter(|s| !s.is_empty())
                .fold(HashMap::new(), |mut acc, pair| {
                    if let Some((k, v)) = pair.split_once('=') {
                        acc.entry(k.to_string())
                            .or_insert_with(Vec::new)
                            .push(v.to_string());
                    }
                    acc
                });

            assert_eq!(
                vec!["revision_input".to_string()],
                *params.get("revision").unwrap()
            );
            assert_eq!(vec!["123455"], *params.get("startDate").unwrap());
            assert_eq!(vec!["123456"], *params.get("endDate").unwrap());
            assert_eq!(
                vec!["com.example.1", "com.example.2"],
                *params.get("productId").unwrap()
            );
            assert_eq!(
                vec!["CONSUMABLE", "AUTO_RENEWABLE"],
                *params.get("productType").unwrap()
            );
            assert_eq!(vec!["ASCENDING"], *params.get("sort").unwrap());
            assert_eq!(
                vec!["sub_group_id", "sub_group_id_2"],
                *params
                    .get("subscriptionGroupIdentifier")
                    .unwrap()
            );
            assert_eq!(
                vec!["FAMILY_SHARED"],
                *params
                    .get("inAppOwnershipType")
                    .unwrap()
            );
            assert_eq!(vec!["false"], *params.get("revoked").unwrap());

            assert!(body.is_empty(), "GET request should have empty body");
        })),
    );

    let request = TransactionHistoryRequest {
        start_date: DateTime::from_timestamp(123, 455000000),
        end_date: DateTime::from_timestamp(123, 456000000),
        product_ids: Some(vec![
            "com.example.1".to_string(),
            "com.example.2".to_string(),
        ]),
        product_types: Some(vec![ProductType::Consumable, ProductType::AutoRenewable]),
        sort: Some(Order::Ascending),
        subscription_group_identifiers: Some(vec![
            "sub_group_id".to_string(),
            "sub_group_id_2".to_string(),
        ]),
        in_app_ownership_type: Some(InAppOwnershipType::FamilyShared),
        revoked: Some(false),
    };

    let response = client
        .get_transaction_history(
            "1234",
            Some("revision_input"),
            &request,
            GetTransactionHistoryVersion::V2,
        )
        .await
        .unwrap();

    assert_eq!("revision_output", response.revision.unwrap());
    assert_eq!(response.has_more, Some(true));
    assert_eq!("com.example", response.bundle_id.unwrap().as_str());
    assert_eq!(323232, response.app_apple_id.unwrap());
    assert_eq!(Environment::LocalTesting, response.environment.unwrap());
    assert_eq!(
        vec!["signed_transaction_value", "signed_transaction_value2"],
        response.signed_transactions.unwrap()
    );
}

#[tokio::test]
async fn test_get_transaction_info() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/transactionInfoResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::GET, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/transactions/1234",
                req.uri().to_string()
            );
            assert!(body.is_empty(), "GET request should have empty body");
        })),
    );

    let response = client
        .get_transaction_info("1234")
        .await
        .unwrap();
    assert_eq!(
        "signed_transaction_info_value",
        response
            .signed_transaction_info
            .unwrap()
    );
}

#[tokio::test]
async fn test_app_transaction_info() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/appTransactionInfoResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::GET, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/transactions/appTransactions/1234",
                req.uri().to_string()
            );
            assert!(body.is_empty(), "GET request should have empty body");
        })),
    );

    let response = client
        .get_app_transaction_info("1234")
        .await
        .unwrap();
    assert_eq!(
        "signed_app_transaction_info_value",
        response
            .signed_app_transaction_info
            .unwrap()
    );
}

#[tokio::test]
async fn test_app_transaction_info_invalid_transaction_id() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/invalidTransactionIdError.json",
        StatusCode::BAD_REQUEST,
        None,
    );

    let result = client
        .get_app_transaction_info("invalid_id")
        .await;

    assert!(result.is_err());
    let err = result.unwrap_err();
    assert_eq!(400, err.status());
    assert_eq!(ApiErrorCode::InvalidTransactionId, err.api_error());
    assert_eq!(Some(4000006), err.raw_code());
    assert_eq!(Some("Invalid transaction id."), err.message());
}

#[tokio::test]
async fn test_app_transaction_info_transaction_id_not_found() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/transactionIdNotFoundError.json",
        StatusCode::NOT_FOUND,
        None,
    );

    let result = client
        .get_app_transaction_info("not_found_id")
        .await;

    assert!(result.is_err());
    let err = result.unwrap_err();
    assert_eq!(404, err.status());
    assert_eq!(ApiErrorCode::TransactionIdNotFound, err.api_error());
    assert_eq!(Some(4040010), err.raw_code());
    assert_eq!(Some("Transaction id not found."), err.message());
}

#[tokio::test]
async fn test_app_transaction_info_app_transaction_does_not_exist() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/appTransactionDoesNotExistError.json",
        StatusCode::NOT_FOUND,
        None,
    );

    let result = client
        .get_app_transaction_info("no_app_transaction")
        .await;

    assert!(result.is_err());
    let err = result.unwrap_err();
    assert_eq!(404, err.status());
    assert_eq!(ApiErrorCode::AppTransactionDoesNotExist, err.api_error());
    assert_eq!(Some(4040019), err.raw_code());
    assert_eq!(
        Some("No AppTransaction exists for the customer."),
        err.message()
    );
}

#[tokio::test]
async fn test_look_up_order_id() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/lookupOrderIdResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::GET, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/lookup/W002182",
                req.uri().to_string()
            );
            // GET request should have empty body
            assert!(body.is_empty(), "GET request should have empty body");
        })),
    );

    let response = client
        .look_up_order_id("W002182")
        .await
        .unwrap();
    assert_eq!(Some(OrderLookupStatus::Invalid), response.status);
    assert_eq!(
        vec!["signed_transaction_one", "signed_transaction_two"],
        response
            .signed_transactions
            .as_deref()
            .expect("Expect signed_transactions")
    );
}

#[tokio::test]
async fn test_request_test_notification() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/requestTestNotificationResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::POST, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/notifications/test",
                req.uri().to_string()
            );
            // POST request with no parameters should have empty body
            assert!(
                body.is_empty(),
                "POST request should have empty body for test notification"
            );
        })),
    );

    let response = client
        .request_test_notification()
        .await
        .unwrap();
    assert_eq!(
        "ce3af791-365e-4c60-841b-1674b43c1609",
        response
            .test_notification_token
            .unwrap()
    );
}

#[tokio::test]
async fn test_send_consumption_data() {
    let client = app_store_server_api_client(
        "".into(),
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::PUT, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/transactions/consumption/49571273",
                req.uri().to_string()
            );
            assert_eq!(
                "application/json",
                req.headers()
                    .get("Content-Type")
                    .unwrap()
                    .to_str()
                    .unwrap()
            );
            let decoded_json: HashMap<String, Value> = serde_json::from_slice(body).unwrap();
            assert!(decoded_json["customerConsented"]
                .as_bool()
                .unwrap());
            assert_eq!(
                1,
                decoded_json["consumptionStatus"]
                    .as_i64()
                    .unwrap()
            );
            assert_eq!(
                2,
                decoded_json["platform"]
                    .as_i64()
                    .unwrap()
            );
            assert!(!decoded_json["sampleContentProvided"]
                .as_bool()
                .unwrap());
            assert_eq!(
                3,
                decoded_json["deliveryStatus"]
                    .as_i64()
                    .unwrap()
            );
            assert_eq!(
                "7389A31A-FB6D-4569-A2A6-DB7D85D84813"
                    .to_lowercase()
                    .as_str(),
                decoded_json["appAccountToken"]
                    .as_str()
                    .unwrap()
            );
            assert_eq!(
                4,
                decoded_json["accountTenure"]
                    .as_i64()
                    .unwrap()
            );
            assert_eq!(
                5,
                decoded_json["playTime"]
                    .as_i64()
                    .unwrap()
            );
            assert_eq!(
                6,
                decoded_json["lifetimeDollarsRefunded"]
                    .as_i64()
                    .unwrap()
            );
            assert_eq!(
                7,
                decoded_json["lifetimeDollarsPurchased"]
                    .as_i64()
                    .unwrap()
            );
            assert_eq!(
                4,
                decoded_json["userStatus"]
                    .as_i64()
                    .unwrap()
            );
            assert_eq!(
                3,
                decoded_json["refundPreference"]
                    .as_i64()
                    .unwrap()
            );
        })),
    );

    let consumption_request = ConsumptionRequestV1 {
        customer_consented: true.into(),
        consumption_status: ConsumptionStatus::NotConsumed.into(),
        platform: Platform::NonApple.into(),
        sample_content_provided: false.into(),
        delivery_status: DeliveryStatusV1::DidNotDeliverDueToServerOutage.into(),
        app_account_token: Some(Uuid::parse_str("7389a31a-fb6d-4569-a2a6-db7d85d84813").unwrap()),
        account_tenure: AccountTenure::ThirtyDaysToNinetyDays.into(),
        play_time: PlayTime::OneDayToFourDays.into(),
        lifetime_dollars_refunded:
            LifetimeDollarsRefunded::OneThousandDollarsToOneThousandNineHundredNinetyNineDollarsAndNinetyNineCents
                .into(),
        lifetime_dollars_purchased: LifetimeDollarsPurchased::TwoThousandDollarsOrGreater.into(),
        user_status: UserStatus::LimitedAccess.into(),
        refund_preference: RefundPreferenceV1::NoPreference.into(),
    };

    client
        .send_consumption_data("49571273", &consumption_request)
        .await
        .unwrap();
}

#[tokio::test]
async fn test_send_consumption_information() {
    let client = app_store_server_api_client(
        "".into(),
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::PUT, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v2/transactions/consumption/49571273",
                req.uri().to_string()
            );
            assert_eq!(
                "application/json",
                req.headers()
                    .get("Content-Type")
                    .unwrap()
                    .to_str()
                    .unwrap()
            );
            let decoded_json: HashMap<String, Value> = serde_json::from_slice(body).unwrap();
            assert!(decoded_json["customerConsented"]
                .as_bool()
                .unwrap());
            assert!(!decoded_json["sampleContentProvided"]
                .as_bool()
                .unwrap());
            assert_eq!(
                "DELIVERED",
                decoded_json["deliveryStatus"]
                    .as_str()
                    .unwrap()
            );
            assert_eq!(
                50000,
                decoded_json["consumptionPercentage"]
                    .as_i64()
                    .unwrap()
            );
            assert_eq!(
                "GRANT_FULL",
                decoded_json["refundPreference"]
                    .as_str()
                    .unwrap()
            );
        })),
    );

    let consumption_request = ConsumptionRequest {
        customer_consented: true,
        delivery_status: DeliveryStatus::Delivered,
        sample_content_provided: false,
        consumption_percentage: Some(50000),
        refund_preference: Some(RefundPreference::GrantFull),
    };

    client
        .send_consumption_information("49571273", &consumption_request)
        .await
        .unwrap();
}

#[tokio::test]
async fn test_send_consumption_information_with_minimal_fields() {
    let client = app_store_server_api_client(
        "".into(),
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::PUT, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v2/transactions/consumption/49571273",
                req.uri().to_string()
            );
            assert_eq!(
                "application/json",
                req.headers()
                    .get("Content-Type")
                    .unwrap()
                    .to_str()
                    .unwrap()
            );
            let decoded_json: HashMap<String, Value> = serde_json::from_slice(body).unwrap();
            assert!(decoded_json["customerConsented"]
                .as_bool()
                .unwrap());
            assert!(!decoded_json["sampleContentProvided"]
                .as_bool()
                .unwrap());
            assert_eq!(
                "UNDELIVERED_QUALITY_ISSUE",
                decoded_json["deliveryStatus"]
                    .as_str()
                    .unwrap()
            );
            assert!(!decoded_json.contains_key("consumptionPercentage"));
            assert!(!decoded_json.contains_key("refundPreference"));
        })),
    );

    let consumption_request = ConsumptionRequest {
        customer_consented: true,
        delivery_status: DeliveryStatus::UndeliveredQualityIssue,
        sample_content_provided: false,
        consumption_percentage: None,
        refund_preference: None,
    };

    client
        .send_consumption_information("49571273", &consumption_request)
        .await
        .unwrap();
}

#[tokio::test]
async fn test_set_app_account_token() {
    let client = app_store_server_api_client(
        "".to_string(),
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::PUT, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/transactions/49571273/appAccountToken",
                req.uri().to_string()
            );

            let decoded_json: HashMap<&str, Value> = serde_json::from_slice(body).unwrap();
            assert_eq!(
                "7389a31a-fb6d-4569-a2a6-db7d85d84813",
                decoded_json["appAccountToken"]
                    .as_str()
                    .unwrap()
            );
        })),
    );

    let token = Uuid::parse_str("7389a31a-fb6d-4569-a2a6-db7d85d84813").unwrap();
    let request = UpdateAppAccountTokenRequest::new(token);

    client
        .set_app_account_token("49571273", &request)
        .await
        .unwrap();
}

#[tokio::test]
async fn test_invalid_app_account_token_uuid_error() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/invalidAppAccountTokenUUIDError.json",
        StatusCode::BAD_REQUEST,
        None,
    );

    let token = Uuid::parse_str("7389a31a-fb6d-4569-a2a6-db7d85d84813").unwrap();
    let request = UpdateAppAccountTokenRequest::new(token);
    let result = client
        .set_app_account_token("1234", &request)
        .await;

    match result {
        Ok(_) => {
            panic!("Unexpected response type");
        }
        Err(error) => {
            assert_eq!(400, error.status());
            assert_eq!(ApiErrorCode::InvalidAppAccountTokenUUID, error.api_error());
            assert_eq!(Some(4000183), error.raw_code());
            assert_eq!(
                "Invalid request. The app account token field must be a valid UUID.",
                error.message().unwrap()
            );
        }
    }
}

#[tokio::test]
async fn test_family_transaction_not_supported_error() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/familyTransactionNotSupportedError.json",
        StatusCode::BAD_REQUEST,
        None,
    );

    let token = Uuid::parse_str("7389a31a-fb6d-4569-a2a6-db7d85d84813").unwrap();
    let request = UpdateAppAccountTokenRequest::new(token);
    let result = client
        .set_app_account_token("1234", &request)
        .await;

    match result {
        Ok(_) => {
            panic!("Unexpected response type");
        }
        Err(error) => {
            assert_eq!(400, error.status());
            assert_eq!(
                ApiErrorCode::FamilyTransactionNotSupported,
                error.api_error()
            );
            assert_eq!(Some(4000185), error.raw_code());
            assert_eq!(
                "Invalid request. Family Sharing transactions aren't supported by this endpoint.",
                error.message().unwrap()
            );
        }
    }
}

#[tokio::test]
async fn test_transaction_id_not_original_transaction_id_error() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/transactionIdNotOriginalTransactionId.json",
        StatusCode::BAD_REQUEST,
        None,
    );

    let token = Uuid::parse_str("7389a31a-fb6d-4569-a2a6-db7d85d84813").unwrap();
    let request = UpdateAppAccountTokenRequest::new(token);
    let result = client
        .set_app_account_token("1234", &request)
        .await;

    match result {
        Ok(_) => {
            panic!("Unexpected response type");
        }
        Err(error) => {
            assert_eq!(400, error.status());
            assert_eq!(
                ApiErrorCode::TransactionIdNotOriginalTransactionId,
                error.api_error()
            );
            assert_eq!(Some(4000187), error.raw_code());
            assert_eq!(
                "Invalid request. The transaction ID provided is not an original transaction ID.",
                error.message().unwrap()
            );
        }
    }
}

#[tokio::test]
async fn test_headers() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/transactionInfoResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, body| {
            let headers = req.headers();
            assert!(headers
                .get("User-Agent")
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("app-store-server-library/rust"));
            assert_eq!("application/json", headers.get("Accept").unwrap());
            let authorization = headers
                .get("Authorization")
                .unwrap()
                .to_str()
                .unwrap();
            assert!(authorization.starts_with("Bearer "));
            let token_components: Vec<&str> = authorization[7..].split('.').collect();
            let header_data = BASE64_STANDARD_NO_PAD
                .decode(token_components[0])
                .unwrap();
            let payload_data = BASE64_STANDARD_NO_PAD
                .decode(token_components[1])
                .unwrap();
            let header: HashMap<String, Value> = serde_json::from_slice(&header_data).unwrap();
            let payload: HashMap<String, Value> = serde_json::from_slice(&payload_data).unwrap();

            assert_eq!("appstoreconnect-v1", payload["aud"].as_str().unwrap());
            assert_eq!("issuerId", payload["iss"].as_str().unwrap());
            assert_eq!("keyId", header["kid"].as_str().unwrap());
            assert_eq!("com.example", payload["bid"].as_str().unwrap());
            assert_eq!("ES256", header["alg"].as_str().unwrap());
            assert!(body.is_empty(), "GET request should have empty body");
        })),
    );

    let _ = client
        .get_transaction_info("1234")
        .await;
}

#[tokio::test]
async fn test_api_error() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/apiException.json",
        StatusCode::INTERNAL_SERVER_ERROR,
        None,
    );
    let result = client
        .get_transaction_info("1234")
        .await;

    match result {
        Ok(_) => {
            panic!("Unexpected response type");
        }
        Err(error) => {
            assert_eq!(500, error.status());
            assert_eq!(ApiErrorCode::GeneralInternal, error.api_error());
            assert_eq!(5000000, error.raw_code().unwrap());
            assert_eq!("An unknown error occurred.", error.message().unwrap());
        }
    }
}

#[tokio::test]
async fn test_api_too_many_requests() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/apiTooManyRequestsException.json",
        StatusCode::TOO_MANY_REQUESTS,
        None,
    );
    let result = client
        .get_transaction_info("1234")
        .await;

    match result {
        Ok(_) => {
            panic!("Unexpected response type");
        }
        Err(error) => {
            assert_eq!(429, error.status());
            assert_eq!(ApiErrorCode::RateLimitExceeded, error.api_error());
            assert_eq!(Some(4290000), error.raw_code());
            assert_eq!("Rate limit exceeded.", error.message().unwrap());
        }
    }
}

#[tokio::test]
async fn test_api_unknown_error() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/apiUnknownError.json",
        StatusCode::BAD_REQUEST,
        None,
    );
    let result = client
        .get_transaction_info("1234")
        .await;

    match result {
        Ok(_) => {
            panic!("Unexpected response type");
        }
        Err(error) => {
            assert_eq!(400, error.status());
            assert_eq!(ApiErrorCode::Unknown, error.api_error());
            assert_eq!("Testing error.", error.message().unwrap());
        }
    }
}

#[tokio::test]
async fn test_decoding_with_malformed_json() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/transactionHistoryResponseWithMalformedAppAppleId.json",
        StatusCode::OK,
        None,
    );

    let request = TransactionHistoryRequest {
        start_date: DateTime::from_timestamp(123, 455000000),
        end_date: DateTime::from_timestamp(123, 456000000),
        product_ids: vec!["com.example.1".to_string(), "com.example.2".to_string()].into(),
        product_types: vec![ProductType::Consumable, ProductType::AutoRenewable].into(),
        sort: Some(Order::Ascending),
        subscription_group_identifiers: vec!["sub_group_id".to_string(), "sub_group_id_2".to_string()].into(),
        in_app_ownership_type: Some(InAppOwnershipType::FamilyShared),
        revoked: Some(false),
    };

    let result = client
        .get_transaction_history_v1("1234", Some("revision_input"), request)
        .await;
    match result {
        Ok(_) => {
            panic!("Unexpected response type");
        }
        Err(error) => {
            assert_eq!(500, error.status());
            assert_eq!(ApiErrorCode::Unknown, error.api_error());
            assert_eq!(
                "Failed to deserialize response JSON",
                error.message().unwrap()
            );
        }
    }
}

#[tokio::test]
async fn test_send_consumption_data_with_null_app_account_token() {
    let client = app_store_server_api_client(
        "".into(),
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::PUT, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/transactions/consumption/49571273",
                req.uri().to_string()
            );
            assert_eq!(
                "application/json",
                req.headers()
                    .get("Content-Type")
                    .unwrap()
                    .to_str()
                    .unwrap()
            );
            let decoded_json: HashMap<String, Value> = serde_json::from_slice(body).unwrap();
            assert!(decoded_json["customerConsented"]
                .as_bool()
                .unwrap());
            assert_eq!(
                1,
                decoded_json["consumptionStatus"]
                    .as_i64()
                    .unwrap()
            );
            assert_eq!(
                2,
                decoded_json["platform"]
                    .as_i64()
                    .unwrap()
            );
            assert!(!decoded_json["sampleContentProvided"]
                .as_bool()
                .unwrap());
            assert_eq!(
                3,
                decoded_json["deliveryStatus"]
                    .as_i64()
                    .unwrap()
            );
            assert_eq!(
                "",
                decoded_json["appAccountToken"]
                    .as_str()
                    .unwrap()
            );
            assert_eq!(
                4,
                decoded_json["accountTenure"]
                    .as_i64()
                    .unwrap()
            );
            assert_eq!(
                5,
                decoded_json["playTime"]
                    .as_i64()
                    .unwrap()
            );
            assert_eq!(
                6,
                decoded_json["lifetimeDollarsRefunded"]
                    .as_i64()
                    .unwrap()
            );
            assert_eq!(
                7,
                decoded_json["lifetimeDollarsPurchased"]
                    .as_i64()
                    .unwrap()
            );
            assert_eq!(
                4,
                decoded_json["userStatus"]
                    .as_i64()
                    .unwrap()
            );
        })),
    );

    let consumption_request = ConsumptionRequestV1 {
        customer_consented: true.into(),
        consumption_status: ConsumptionStatus::NotConsumed.into(),
        platform: Platform::NonApple.into(),
        sample_content_provided: false.into(),
        delivery_status: DeliveryStatusV1::DidNotDeliverDueToServerOutage.into(),
        app_account_token: None,
        account_tenure: AccountTenure::ThirtyDaysToNinetyDays.into(),
        play_time: PlayTime::OneDayToFourDays.into(),
        lifetime_dollars_refunded:
            LifetimeDollarsRefunded::OneThousandDollarsToOneThousandNineHundredNinetyNineDollarsAndNinetyNineCents
                .into(),
        lifetime_dollars_purchased: LifetimeDollarsPurchased::TwoThousandDollarsOrGreater.into(),
        user_status: UserStatus::LimitedAccess.into(),
        refund_preference: None,
    };

    client
        .send_consumption_data("49571273", &consumption_request)
        .await
        .unwrap();
}

#[tokio::test]
async fn test_get_notification_history_with_microsecond_values() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/getNotificationHistoryResponse.json",
        StatusCode::OK,
        Some(Box::new(|_req, body| {
            let decoded_json: HashMap<String, Value> = serde_json::from_slice(body).unwrap();
            // Microseconds should be truncated to milliseconds
            // When 900_000 nanoseconds (0.9ms) is added, it rounds to 1698148900001
            // When 1_000_000 nanoseconds (1ms) is added, it becomes 1698148950001
            assert_eq!(
                1698148900001,
                decoded_json["startDate"]
                    .as_i64()
                    .unwrap()
            );
            assert_eq!(
                1698148950001,
                decoded_json["endDate"]
                    .as_i64()
                    .unwrap()
            );
        })),
    );

    let notification_history_request = NotificationHistoryRequest {
        start_date: DateTime::from_timestamp(1698148900, 900_000).unwrap(), // 900_000 nanoseconds = 0.9 milliseconds
        end_date: DateTime::from_timestamp(1698148950, 1_000_000).unwrap(), // 1_000_000 nanoseconds = 1 millisecond
        notification_type: NotificationTypeV2::Subscribed.into(),
        notification_subtype: Subtype::InitialBuy.into(),
        transaction_id: Some("999733843".to_string()),
        only_failures: Some(true),
    };

    let _ = client
        .get_notification_history(
            "a036bc0e-52b8-4bee-82fc-8c24cb6715d6",
            &notification_history_request,
        )
        .await;
}

#[test]
fn test_xcode_environment_is_rejected() {
    // Xcode environment should not be allowed for AppStoreServerAPIClient
    // This test ensures we don't accidentally allow it in the future
    // Note: In Rust, we handle this at compile time with the Environment enum,
    // but we can test that LocalTesting environment (which maps to Xcode in some contexts) works
    let mock_transport = MockTransport::new(String::new(), StatusCode::OK, None);

    let result = AppStoreServerApiClient::new(
        vec![],
        "test_key_id",
        "test_issuer_id",
        "com.test.app",
        Environment::Xcode,
        mock_transport,
    );

    assert!(result.is_err());
    match result {
        Err(ConfigurationError::InvalidEnvironment(msg)) => {
            assert!(msg.contains("Xcode environment is not supported"));
        }
        _ => panic!("Expected InvalidEnvironment error"),
    }
}

#[test]
fn test_sandbox_environment_is_accepted() {
    let mock_transport = MockTransport::new(String::new(), StatusCode::OK, None);

    let result = AppStoreServerApiClient::new(
        vec![],
        "test_key_id",
        "test_issuer_id",
        "com.test.app",
        Environment::Sandbox,
        mock_transport,
    );

    assert!(result.is_ok());
}

#[test]
fn test_production_environment_is_accepted() {
    let mock_transport = MockTransport::new(String::new(), StatusCode::OK, None);

    let result = AppStoreServerApiClient::new(
        vec![],
        "test_key_id",
        "test_issuer_id",
        "com.test.app",
        Environment::Production,
        mock_transport,
    );

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_upload_image() {
    let client = app_store_server_api_client(
        "".to_string(),
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::PUT, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/messaging/image/a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890",
                req.uri().to_string()
            );
            assert_eq!(
                "image/png",
                req.headers()
                    .get("Content-Type")
                    .unwrap()
                    .to_str()
                    .unwrap()
            );
            assert!(!body.is_empty());
            assert_eq!(&vec![1, 2, 3], body);
        })),
    );

    let result = client
        .upload_image(
            Uuid::parse_str("a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890").unwrap(),
            vec![1, 2, 3],
            None,
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_delete_image() {
    let client = app_store_server_api_client(
        "".to_string(),
        StatusCode::OK,
        Some(Box::new(|req, _body| {
            assert_eq!(&Method::DELETE, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/messaging/image/a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890",
                req.uri().to_string()
            );
        })),
    );

    let result = client
        .delete_image(Uuid::parse_str("a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890").unwrap())
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_image_list() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/getImageListResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, _body| {
            assert_eq!(&Method::GET, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/messaging/image/list",
                req.uri().to_string()
            );
        })),
    );

    let result = client.get_image_list().await;

    assert!(result.is_ok());
    let response = result.unwrap();
    assert_eq!(
        1,
        response
            .image_identifiers
            .as_ref()
            .unwrap()
            .len()
    );
    assert_eq!(
        Some(Uuid::parse_str("a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890").unwrap()),
        response
            .image_identifiers
            .as_ref()
            .unwrap()[0]
            .image_identifier
    );
    assert_eq!(
        Some(ImageState::Approved),
        response
            .image_identifiers
            .as_ref()
            .unwrap()[0]
            .image_state
    );
    assert_eq!(
        Some(ImageSize::FullSize),
        response
            .image_identifiers
            .as_ref()
            .unwrap()[0]
            .image_size
    );
}

#[tokio::test]
async fn test_upload_message() {
    let client = app_store_server_api_client(
        "".to_string(),
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::PUT, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/messaging/message/a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890",
                req.uri().to_string()
            );
            let decoded_json: HashMap<String, Value> = serde_json::from_slice(body).unwrap();
            assert_eq!("Header text", decoded_json["header"].as_str().unwrap());
            assert_eq!("Body text", decoded_json["body"].as_str().unwrap());
        })),
    );

    let upload_message_request_body = UploadMessageRequestBody::new(
        "Header text".to_string(),
        "Body text".to_string(),
        None,
        None,
        None,
    )
    .unwrap();
    let result = client
        .upload_message(
            Uuid::parse_str("a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890").unwrap(),
            &upload_message_request_body,
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_upload_message_with_image() {
    let client = app_store_server_api_client(
        "".to_string(),
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::PUT, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/messaging/message/a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890",
                req.uri().to_string()
            );
            let decoded_json: HashMap<String, Value> = serde_json::from_slice(body).unwrap();
            assert_eq!("Header text", decoded_json["header"].as_str().unwrap());
            assert_eq!("Body text", decoded_json["body"].as_str().unwrap());
            let image = decoded_json["image"]
                .as_object()
                .unwrap();
            assert_eq!(
                "b2c3d4e5-f6a7-8901-b2c3-d4e5f6a78901",
                image["imageIdentifier"]
                    .as_str()
                    .unwrap()
            );
            assert_eq!("Alt text", image["altText"].as_str().unwrap());
        })),
    );

    let image = UploadMessageImage::new(
        Uuid::parse_str("b2c3d4e5-f6a7-8901-b2c3-d4e5f6a78901").unwrap(),
        "Alt text".to_string(),
    )
    .unwrap();
    let upload_message_request_body = UploadMessageRequestBody::new(
        "Header text".to_string(),
        "Body text".to_string(),
        Some(image),
        None,
        None,
    )
    .unwrap();
    let result = client
        .upload_message(
            Uuid::parse_str("a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890").unwrap(),
            &upload_message_request_body,
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_delete_message() {
    let client = app_store_server_api_client(
        "".to_string(),
        StatusCode::OK,
        Some(Box::new(|req, _body| {
            assert_eq!(&Method::DELETE, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/messaging/message/a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890",
                req.uri().to_string()
            );
        })),
    );

    let result = client
        .delete_message(Uuid::parse_str("a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890").unwrap())
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_message_list() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/getMessageListResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, _body| {
            assert_eq!(&Method::GET, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/messaging/message/list",
                req.uri().to_string()
            );
        })),
    );

    let result = client.get_message_list().await;

    assert!(result.is_ok());
    let response = result.unwrap();
    assert_eq!(
        1,
        response
            .message_identifiers
            .as_ref()
            .unwrap()
            .len()
    );
    assert_eq!(
        Some(Uuid::parse_str("a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890").unwrap()),
        response
            .message_identifiers
            .as_ref()
            .unwrap()[0]
            .message_identifier
    );
    assert_eq!(
        Some(MessageState::Approved),
        response
            .message_identifiers
            .as_ref()
            .unwrap()[0]
            .message_state
    );
}

#[tokio::test]
async fn test_set_default_configuration() {
    let client = app_store_server_api_client(
        "".to_string(),
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::PUT, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/messaging/default/com.example.product/en-US",
                req.uri().to_string()
            );
            let decoded_json: HashMap<String, Value> = serde_json::from_slice(body).unwrap();
            assert_eq!(
                "a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890",
                decoded_json["messageIdentifier"]
                    .as_str()
                    .unwrap()
            );
        })),
    );

    let default_configuration_request = DefaultConfigurationRequest {
        message_identifier: Some(Uuid::parse_str("a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890").unwrap()),
    };
    let result = client
        .configure_default_message(
            "com.example.product",
            "en-US",
            &default_configuration_request,
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_get_default_message_returns_default_configuration_response() {
    let client = app_store_server_api_client(
        serde_json::json!({
            "messageIdentifier": "8118cbc9-83b8-46c7-a879-2247714d92f8"
        })
        .to_string(),
        StatusCode::OK,
        Some(Box::new(|req, _body| {
            assert_eq!(&Method::GET, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/messaging/default/com.example.product/en-US",
                req.uri().to_string()
            );
        })),
    );

    let result = client
        .get_default_message("com.example.product", "en-US")
        .await;

    let response = result.expect("expected successful response");
    assert_eq!(
        response.message_identifier,
        uuid::Uuid::parse_str("8118cbc9-83b8-46c7-a879-2247714d92f8").unwrap()
    );
}

#[tokio::test]
async fn test_delete_default_configuration() {
    let client = app_store_server_api_client(
        "".to_string(),
        StatusCode::OK,
        Some(Box::new(|req, _body| {
            assert_eq!(&Method::DELETE, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/messaging/default/com.example.product/en-US",
                req.uri().to_string()
            );
        })),
    );

    let result = client
        .delete_default_message("com.example.product", "en-US")
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_finish_transaction() {
    let client = app_store_server_api_client(
        "".to_string(),
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::POST, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/transactions/1234/finish",
                req.uri().to_string()
            );
            assert!(body.is_empty(), "POST request should have empty body");
        })),
    );

    let result = client.finish_transaction("1234").await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_upload_message_with_bullet_points() {
    let client = app_store_server_api_client(
        "".to_string(),
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::PUT, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/messaging/message/a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890",
                req.uri().to_string()
            );
            let decoded_json: HashMap<String, Value> = serde_json::from_slice(body).unwrap();
            assert_eq!("Header text", decoded_json["header"].as_str().unwrap());
            assert_eq!("Body text", decoded_json["body"].as_str().unwrap());
            assert_eq!(
                "ABOVE_IMAGE",
                decoded_json["headerPosition"]
                    .as_str()
                    .unwrap()
            );
            let image = decoded_json["image"]
                .as_object()
                .unwrap();
            assert_eq!(
                "b2c3d4e5-f6a7-8901-b2c3-d4e5f6a78901",
                image["imageIdentifier"]
                    .as_str()
                    .unwrap()
            );
            assert_eq!("Alt text", image["altText"].as_str().unwrap());
            let bullet_points = decoded_json["bulletPoints"]
                .as_array()
                .unwrap();
            assert_eq!(1, bullet_points.len());
            assert_eq!(
                "Bullet text",
                bullet_points[0]["text"]
                    .as_str()
                    .unwrap()
            );
            assert_eq!(
                "c3d4e5f6-a7b8-9012-c3d4-e5f6a7b89012",
                bullet_points[0]["imageIdentifier"]
                    .as_str()
                    .unwrap()
            );
            assert_eq!(
                "Bullet alt text",
                bullet_points[0]["altText"]
                    .as_str()
                    .unwrap()
            );
        })),
    );

    let image = UploadMessageImage::new(
        Uuid::parse_str("b2c3d4e5-f6a7-8901-b2c3-d4e5f6a78901").unwrap(),
        "Alt text".to_string(),
    )
    .unwrap();
    let bullet_point = BulletPoint::new(
        "Bullet text".to_string(),
        Uuid::parse_str("c3d4e5f6-a7b8-9012-c3d4-e5f6a7b89012").unwrap(),
        "Bullet alt text".to_string(),
    )
    .unwrap();
    let upload_message_request_body = UploadMessageRequestBody::new(
        "Header text".to_string(),
        "Body text".to_string(),
        Some(image),
        Some(vec![bullet_point]),
        Some(HeaderPosition::AboveImage),
    )
    .unwrap();
    let result = client
        .upload_message(
            Uuid::parse_str("a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890").unwrap(),
            &upload_message_request_body,
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_configure_realtime_url() {
    let client = app_store_server_api_client(
        "".to_string(),
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::PUT, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/messaging/realtime/url",
                req.uri().to_string()
            );
            let decoded_json: HashMap<String, Value> = serde_json::from_slice(body).unwrap();
            assert_eq!(
                "https://example.com/realtime",
                decoded_json["realtimeURL"]
                    .as_str()
                    .unwrap()
            );
        })),
    );

    let realtime_url_request = RealtimeUrlRequest::new("https://example.com/realtime".to_string()).unwrap();
    let result = client
        .configure_realtime_url(&realtime_url_request)
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn test_delete_realtime_url() {
    let client = app_store_server_api_client(
        "".to_string(),
        StatusCode::OK,
        Some(Box::new(|req, _body| {
            assert_eq!(&Method::DELETE, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/messaging/realtime/url",
                req.uri().to_string()
            );
        })),
    );

    let result = client.delete_realtime_url().await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_get_realtime_url() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/getRealtimeUrlResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, _body| {
            assert_eq!(&Method::GET, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/messaging/realtime/url",
                req.uri().to_string()
            );
        })),
    );

    let response = client.get_realtime_url().await.unwrap();
    assert_eq!("https://example.com/realtime", response.realtime_url);
}

#[tokio::test]
async fn test_initiate_performance_test() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/performanceTestResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::POST, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/messaging/performanceTest",
                req.uri().to_string()
            );
            let decoded_json: HashMap<String, Value> = serde_json::from_slice(body).unwrap();
            assert_eq!(
                "70000500092808",
                decoded_json["originalTransactionId"]
                    .as_str()
                    .unwrap()
            );
        })),
    );

    let performance_test_request = PerformanceTestRequest {
        original_transaction_id: "70000500092808".to_string(),
    };
    let response = client
        .initiate_performance_test(&performance_test_request)
        .await
        .unwrap();

    assert_eq!(10, response.config.max_concurrent_requests);
    assert_eq!(100, response.config.total_requests);
    assert_eq!(60000, response.config.total_duration);
    assert_eq!(500, response.config.response_time_threshold);
    assert_eq!(95, response.config.success_rate_threshold);
    assert_eq!(
        Uuid::parse_str("c4b87a1d-2e3f-4a5b-9c6d-7e8f9a0b1c2d").unwrap(),
        response.request_id
    );
}

#[tokio::test]
async fn test_get_performance_test_results() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/performanceTestResultResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, _body| {
            assert_eq!(&Method::GET, req.method());
            assert_eq!(
                "https://local-testing-base-url/inApps/v1/messaging/performanceTest/result/c4b87a1d-2e3f-4a5b-9c6d-7e8f9a0b1c2d",
                req.uri().to_string()
            );
        })),
    );

    let response = client
        .get_performance_test_results(Uuid::parse_str("c4b87a1d-2e3f-4a5b-9c6d-7e8f9a0b1c2d").unwrap())
        .await
        .unwrap();

    assert_eq!(10, response.config.max_concurrent_requests);
    assert_eq!(100, response.config.total_requests);
    assert_eq!(60000, response.config.total_duration);
    assert_eq!(500, response.config.response_time_threshold);
    assert_eq!(95, response.config.success_rate_threshold);
    assert_eq!("https://example.com/retention", response.target);
    assert_eq!(Some(PerformanceTestStatus::Pass), response.result);
    assert_eq!(98, response.success_rate);
    assert_eq!(0, response.num_pending);
    assert_eq!(120, response.response_times.average);
    assert_eq!(100, response.response_times.p50);
    assert_eq!(200, response.response_times.p90);
    assert_eq!(250, response.response_times.p95);
    assert_eq!(400, response.response_times.p99);
    let failures = response
        .failures
        .as_ref()
        .expect("Expect failures");
    assert_eq!(Some(&1), failures.get(&SendAttemptResult::TimedOut));
    assert_eq!(Some(&1), failures.get(&SendAttemptResult::NoResponse));
}

#[tokio::test]
async fn test_customer_groups() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/getCustomerGroupsResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::GET, req.method());
            assert_eq!(
                "https://local-testing-base-url/groups/v1/currentGroups/1234",
                req.uri().to_string()
            );
            assert!(body.is_empty(), "GET request should have empty body");
        })),
    );

    let response = client
        .get_customer_groups("1234")
        .await
        .unwrap();
    let groups = response.groups.expect("Expect groups");
    assert_eq!(2, groups.len());

    assert_eq!(Some("900000000000000000"), groups[0].group_id.as_deref());
    assert_eq!(Some(GroupType::Organization), groups[0].group_type);
    let roles = groups[0]
        .roles
        .as_ref()
        .expect("Expect roles");
    assert_eq!(2, roles.len());
    assert_eq!(
        Some("example.productId.one"),
        roles[0].product_id.as_deref()
    );
    assert_eq!(Some(Role::Admin), roles[0].role);
    assert_eq!(
        Some("example.productId.two"),
        roles[1].product_id.as_deref()
    );
    assert_eq!(Some(Role::None), roles[1].role);

    assert_eq!(Some("900000000000000001"), groups[1].group_id.as_deref());
    assert_eq!(Some(GroupType::Consumer), groups[1].group_type);
    assert!(groups[1].roles.is_none());
}

#[tokio::test]
async fn test_customer_groups_transaction_id_not_found() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/transactionIdNotFoundError.json",
        StatusCode::NOT_FOUND,
        None,
    );

    let err = client
        .get_customer_groups("not_found_id")
        .await
        .unwrap_err();
    assert_eq!(404, err.status());
    assert_eq!(ApiErrorCode::TransactionIdNotFound, err.api_error());
}

#[tokio::test]
async fn test_group_members() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/getGroupMembersResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::GET, req.method());
            assert_eq!(
                "https://local-testing-base-url/groups/v1/group/900000000000000000?paginationToken=a%2Fb%3Dc&limit=50",
                req.uri().to_string()
            );
            assert!(body.is_empty(), "GET request should have empty body");
        })),
    );

    let response = client
        .get_group_members("900000000000000000", Some("a/b=c"), Some(50))
        .await
        .unwrap();
    let members = response
        .members
        .expect("Expect members");
    assert_eq!(2, members.len());
    assert_eq!(
        Some("700000000000000000"),
        members[0].app_transaction_id.as_deref()
    );
    assert_eq!(
        Some("700000000000000001"),
        members[1].app_transaction_id.as_deref()
    );
    assert_eq!(
        Some("next_page_token"),
        response.pagination_token.as_deref()
    );
    assert_eq!(Some(true), response.has_more);
}

#[tokio::test]
async fn test_group_members_without_query() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/getGroupMembersResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, _body| {
            assert_eq!(
                "https://local-testing-base-url/groups/v1/group/900000000000000000",
                req.uri().to_string()
            );
        })),
    );

    assert!(client
        .get_group_members("900000000000000000", None, None)
        .await
        .is_ok());
}

#[tokio::test]
async fn test_group_members_errors() {
    let cases = [
        (
            "tests/resources/models/groupNotFoundError.json",
            StatusCode::NOT_FOUND,
            ApiErrorCode::GroupNotFound,
            4040022,
            "Group not found.",
        ),
        (
            "tests/resources/models/invalidGroupIdError.json",
            StatusCode::BAD_REQUEST,
            ApiErrorCode::InvalidGroupId,
            4000225,
            "Invalid request. The group ID is invalid.",
        ),
        (
            "tests/resources/models/invalidLimitError.json",
            StatusCode::BAD_REQUEST,
            ApiErrorCode::InvalidLimit,
            4000004,
            "Invalid request limit.",
        ),
    ];

    for (path, status, code, raw, message) in cases {
        let client = app_store_server_api_client_with_body_from_file(path, status, None);
        let err = client
            .get_group_members("1", None, Some(101))
            .await
            .unwrap_err();
        assert_eq!(status.as_u16(), err.status());
        assert_eq!(code, err.api_error());
        assert_eq!(Some(raw), err.raw_code());
        assert_eq!(Some(message), err.message());
    }
}

#[tokio::test]
async fn test_set_app_account_token_assigned_transaction_not_supported() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/invalidAssignedTransactionNotSupportedError.json",
        StatusCode::BAD_REQUEST,
        None,
    );

    let request = UpdateAppAccountTokenRequest::new(Uuid::parse_str("7389a31a-fb6d-4569-a2a6-db7d85d84813").unwrap());
    let err = client
        .set_app_account_token("49571273", &request)
        .await
        .unwrap_err();
    assert_eq!(400, err.status());
    assert_eq!(
        ApiErrorCode::InvalidAssignedTransactionNotSupported,
        err.api_error()
    );
    assert_eq!(Some(4000227), err.raw_code());
}

#[tokio::test]
async fn test_extend_subscription_renewal_date_assigned_ineligible() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/assignedSubscriptionExtensionIneligibleError.json",
        StatusCode::FORBIDDEN,
        None,
    );

    let request = ExtendRenewalDateRequest {
        extend_by_days: 45,
        extend_reason_code: ExtendReasonCode::CustomerSatisfaction,
        request_identifier: "fdf964a4-233b-486c-aac1-97d8d52688ac".to_string(),
    };
    let err = client
        .extend_subscription_renewal_date("4124214", &request)
        .await
        .unwrap_err();
    assert_eq!(403, err.status());
    assert_eq!(
        ApiErrorCode::AssignedSubscriptionExtensionIneligible,
        err.api_error()
    );
    assert_eq!(Some(4030028), err.raw_code());
    assert_eq!(
        Some("Assigned subscriptions can't get a renewal date extension."),
        err.message()
    );
}

#[tokio::test]
async fn test_seat_info() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/getSeatInfoResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::GET, req.method());
            assert_eq!(
                "https://local-testing-base-url/groups/v1/transactions/1234/seats",
                req.uri().to_string()
            );
            assert!(body.is_empty(), "GET request should have empty body");
        })),
    );

    let response = client
        .get_seat_info("1234")
        .await
        .unwrap();
    assert_eq!(Some(2), response.available_seat_count);
    assert_eq!(Some(5), response.total_seat_count);
    assert_eq!(
        Some(vec![
            Uuid::parse_str("a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890").unwrap(),
            Uuid::parse_str("b2c3d4e5-f6a7-8901-b2c3-d4e5f6a78901").unwrap(),
        ]),
        response.assigned_seat_claim_ids
    );
}

#[tokio::test]
async fn test_claim_seat() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/claimSeatResponse.json",
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::POST, req.method());
            assert_eq!(
                "https://local-testing-base-url/groups/v1/transactions/1234/seats",
                req.uri().to_string()
            );

            let decoded_json: HashMap<&str, Value> = serde_json::from_slice(body).unwrap();
            assert_eq!(
                "fdf964a4-233b-486c-aac1-97d8d52688ac",
                decoded_json["requestIdentifier"]
                    .as_str()
                    .unwrap()
            );
            assert_eq!(
                "700000000000000000",
                decoded_json["appTransactionId"]
                    .as_str()
                    .unwrap()
            );
        })),
    );

    let request =
        ClaimSeatRequest::new("fdf964a4-233b-486c-aac1-97d8d52688ac").with_app_transaction_id("700000000000000000");
    let response = client
        .claim_seat("1234", &request)
        .await
        .unwrap();
    assert_eq!(
        Some(Uuid::parse_str("a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890").unwrap()),
        response.seat_claim_id
    );
}

#[tokio::test]
async fn test_claim_seat_without_app_transaction_id() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/claimSeatResponse.json",
        StatusCode::OK,
        Some(Box::new(|_req, body| {
            let decoded_json: HashMap<&str, Value> = serde_json::from_slice(body).unwrap();
            assert_eq!(1, decoded_json.len());
            assert!(!decoded_json.contains_key("appTransactionId"));
        })),
    );

    assert!(client
        .claim_seat(
            "1234",
            &ClaimSeatRequest::new("fdf964a4-233b-486c-aac1-97d8d52688ac")
        )
        .await
        .is_ok());
}

#[tokio::test]
async fn test_unclaim_seat() {
    let client = app_store_server_api_client(
        "".to_string(),
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::DELETE, req.method());
            assert_eq!(
                "https://local-testing-base-url/groups/v1/transactions/1234/seats/a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890",
                req.uri().to_string()
            );
            assert!(body.is_empty(), "DELETE request should have empty body");
        })),
    );

    let result = client
        .unclaim_seat(
            "1234",
            Uuid::parse_str("a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890").unwrap(),
        )
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_associate_seat() {
    let client = app_store_server_api_client(
        "".to_string(),
        StatusCode::OK,
        Some(Box::new(|req, body| {
            assert_eq!(&Method::POST, req.method());
            assert_eq!(
                "https://local-testing-base-url/groups/v1/transactions/1234/seats/a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890/associate",
                req.uri().to_string()
            );

            let decoded_json: HashMap<&str, Value> = serde_json::from_slice(body).unwrap();
            assert_eq!(
                "700000000000000000",
                decoded_json["appTransactionId"]
                    .as_str()
                    .unwrap()
            );
        })),
    );

    let result = client
        .associate_seat(
            "1234",
            Uuid::parse_str("a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890").unwrap(),
            &AssociateSeatRequest::new("700000000000000000"),
        )
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_seat_management_errors() {
    let cases = [
        (
            "tests/resources/models/bundleTransactionIdNotSupportedError.json",
            StatusCode::BAD_REQUEST,
            ApiErrorCode::BundleTransactionIdNotSupported,
            4000241,
            "Invalid request. Bundle transaction ids aren't supported by this endpoint.",
        ),
        (
            "tests/resources/models/badRequestInvalidTextFieldError.json",
            StatusCode::BAD_REQUEST,
            ApiErrorCode::BadRequestInvalidTextField,
            4000250,
            "Invalid request. A text field is invalid.",
        ),
        (
            "tests/resources/models/noAvailableSeatsError.json",
            StatusCode::BAD_REQUEST,
            ApiErrorCode::NoAvailableSeats,
            4000251,
            "Invalid request. No available seats to claim on this subscription.",
        ),
        (
            "tests/resources/models/transactionNotDevManagedGroupError.json",
            StatusCode::BAD_REQUEST,
            ApiErrorCode::TransactionNotDevManagedGroup,
            4000273,
            "Invalid request. The transaction doesn't represent a developer-managed group subscription.",
        ),
        (
            "tests/resources/models/subscriptionNotActiveError.json",
            StatusCode::FORBIDDEN,
            ApiErrorCode::SubscriptionNotActive,
            4030039,
            "The subscription must be active for the requested operation.",
        ),
        (
            "tests/resources/models/appTransactionIdNotFoundError.json",
            StatusCode::NOT_FOUND,
            ApiErrorCode::AppTransactionIdNotFound,
            4040023,
            "App transaction id not found.",
        ),
        (
            "tests/resources/models/seatClaimIdNotFoundError.json",
            StatusCode::NOT_FOUND,
            ApiErrorCode::SeatClaimIdNotFound,
            4040025,
            "Seat claim id not found.",
        ),
    ];

    for (path, status, code, raw, message) in cases {
        let client = app_store_server_api_client_with_body_from_file(path, status, None);
        let err = client
            .claim_seat(
                "1234",
                &ClaimSeatRequest::new("fdf964a4-233b-486c-aac1-97d8d52688ac"),
            )
            .await
            .unwrap_err();
        assert_eq!(status.as_u16(), err.status());
        assert_eq!(code, err.api_error());
        assert_eq!(Some(raw), err.raw_code());
        assert_eq!(Some(message), err.message());
    }
}

#[tokio::test]
async fn test_unclaim_seat_seat_claim_id_not_found() {
    let client = app_store_server_api_client_with_body_from_file(
        "tests/resources/models/seatClaimIdNotFoundError.json",
        StatusCode::NOT_FOUND,
        None,
    );

    let err = client
        .unclaim_seat(
            "1234",
            Uuid::parse_str("a1b2c3d4-e5f6-7890-a1b2-c3d4e5f67890").unwrap(),
        )
        .await
        .unwrap_err();
    assert_eq!(404, err.status());
    assert_eq!(ApiErrorCode::SeatClaimIdNotFound, err.api_error());
}

fn app_store_server_api_client_with_body_from_file(
    path: &str,
    status: StatusCode,
    request_verifier: Option<RequestVerifier>,
) -> AppStoreServerApiClient<MockTransport> {
    let body = fs::read_to_string(path).expect("Failed to read file");
    app_store_server_api_client(body, status, request_verifier)
}

fn app_store_server_api_client(
    body: String,
    status: StatusCode,
    request_verifier: Option<RequestVerifier>,
) -> AppStoreServerApiClient<MockTransport> {
    let key = fs::read("tests/resources/certs/testSigningKey.p8").expect("Failed to read file");

    let mock_transport = MockTransport::new(body, status, request_verifier);

    AppStoreServerApiClient::new(
        key,
        "keyId",
        "issuerId",
        "com.example",
        Environment::LocalTesting,
        mock_transport,
    )
    .expect("Error creating app store client")
}
