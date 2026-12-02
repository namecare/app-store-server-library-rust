use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::app_store_environment::Environment;

/// The payload data that identifies the seat claims the App Store unclaimed in a group subscription that uses developer-hosted invitations.
///
/// The `ResponseBodyV2DecodedPayload` contains this object when the `notificationType` is `UNCLAIM_SEATS`.
/// The notification applies only to subscriptions with an `invitationManagement` value of `DEVELOPER`.
///
/// [unclaimInfo](https://developer.apple.com/documentation/appstoreservernotifications/unclaiminfo)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UnclaimInfo {
    /// The unique identifier of the app that the notification applies to.
    ///
    /// [appAppleId](https://developer.apple.com/documentation/appstoreservernotifications/appappleid)
    pub app_apple_id: Option<i64>,

    /// The bundle identifier of the app.
    ///
    /// [bundleId](https://developer.apple.com/documentation/appstoreservernotifications/bundleid)
    pub bundle_id: Option<String>,

    /// The server environment that the notification applies to, either sandbox or production.
    ///
    /// [environment](https://developer.apple.com/documentation/appstoreservernotifications/environment)
    pub environment: Option<Environment>,

    /// The original transaction identifier of the group purchaser’s subscription.
    ///
    /// [originalTransactionId](https://developer.apple.com/documentation/appstoreservernotifications/originaltransactionid)
    pub original_transaction_id: Option<String>,

    /// The identifiers of the seat claims that the App Store unclaimed.
    /// Each identifier is a seat claim identifier that the Claim Seat endpoint returned.
    /// Revoke access for the customers you assigned to these seats.
    ///
    /// [unclaimSeatIds](https://developer.apple.com/documentation/appstoreservernotifications/unclaimseatids)
    pub unclaim_seat_ids: Option<Vec<Uuid>>,
}
