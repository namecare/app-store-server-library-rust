use serde::{Deserialize, Serialize};

/// A string that provides details about select notification types in version 2.
///
/// [subtype](https://developer.apple.com/documentation/appstoreservernotifications/subtype)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
pub enum Subtype {
    #[serde(rename = "INITIAL_BUY")]
    InitialBuy,
    #[serde(rename = "RESUBSCRIBE")]
    Resubscribe,
    #[serde(rename = "DOWNGRADE")]
    Downgrade,
    #[serde(rename = "UPGRADE")]
    Upgrade,
    #[serde(rename = "AUTO_RENEW_ENABLED")]
    AutoRenewEnabled,
    #[serde(rename = "AUTO_RENEW_DISABLED")]
    AutoRenewDisabled,
    #[serde(rename = "VOLUNTARY")]
    Voluntary,
    #[serde(rename = "BILLING_RETRY")]
    BillingRetry,
    #[serde(rename = "PRICE_INCREASE")]
    PriceIncrease,
    #[serde(rename = "GRACE_PERIOD")]
    GracePeriod,
    #[serde(rename = "PENDING")]
    Pending,
    #[serde(rename = "ACCEPTED")]
    Accepted,
    #[serde(rename = "BILLING_RECOVERY")]
    BillingRecovery,
    #[serde(rename = "PRODUCT_NOT_FOR_SALE")]
    ProductNotForSale,
    #[serde(rename = "SUMMARY")]
    Summary,
    #[serde(rename = "FAILURE")]
    Failure,
    #[serde(rename = "UNREPORTED")]
    Unreported,
    #[serde(rename = "ACTIVE_TOKEN_REMINDER")]
    ActiveTokenReminder,
    #[serde(rename = "CREATED")]
    Created,
    /// Applies to the `DID_CHANGE_RENEWAL_PREF` notification type. The group purchaser of a
    /// multiseat purchase added seats; the App Store creates an additional transaction for them.
    ///
    /// [INCREASE_QUANTITY](https://developer.apple.com/documentation/appstoreservernotifications/subtype)
    #[serde(rename = "INCREASE_QUANTITY")]
    IncreaseQuantity,
    /// Applies to the `DID_CHANGE_RENEWAL_PREF` notification type. The group purchaser of a
    /// multiseat purchase reduced the number of seats that renew, or undid all or part of an
    /// earlier reduction. Read the renewing seat count from `renewalQuantity`.
    ///
    /// [DECREASE_QUANTITY](https://developer.apple.com/documentation/appstoreservernotifications/subtype)
    #[serde(rename = "DECREASE_QUANTITY")]
    DecreaseQuantity,
    /// Applies to the `REFUND` notification type. The App Store refunded some of the seats of a
    /// multiseat purchase; the transaction remains valid for its remaining seats.
    /// See `revokedSeatQuantity` for the number of revoked seats.
    ///
    /// [SEATS](https://developer.apple.com/documentation/appstoreservernotifications/subtype)
    #[serde(rename = "SEATS")]
    Seats,

    /// A value the App Store sent that this version of the
    /// library does not support, preserved as received.
    #[serde(untagged)]
    NotSupported(String),
}
