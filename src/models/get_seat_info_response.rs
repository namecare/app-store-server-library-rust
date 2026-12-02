use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A response that contains the seat counts and the seat claims of a group subscription that uses developer-hosted invitations.
///
/// [GetSeatInfoResponse](https://developer.apple.com/documentation/appstoreserverapi/getseatinforesponse)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GetSeatInfoResponse {
    /// The number of seats that are available to claim.
    ///
    /// [availableSeatCount](https://developer.apple.com/documentation/appstoreserverapi/availableseatcount)
    pub available_seat_count: Option<i32>,

    /// The total number of seats in the subscription.
    ///
    /// [totalSeatCount](https://developer.apple.com/documentation/appstoreserverapi/totalseatcount)
    pub total_seat_count: Option<i32>,

    /// An array of the identifiers of the active seat claims. The array can contain more
    /// identifiers than `total_seat_count`, if the subscription renews with fewer seats than are claimed.
    ///
    /// [seatClaimId](https://developer.apple.com/documentation/appstoreserverapi/seatclaimid)
    pub assigned_seat_claim_ids: Option<Vec<Uuid>>,
}
