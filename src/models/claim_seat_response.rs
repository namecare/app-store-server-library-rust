use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A response that contains the identifier of a seat claim.
///
/// [ClaimSeatResponse](https://developer.apple.com/documentation/appstoreserverapi/claimseatresponse)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ClaimSeatResponse {
    /// The identifier of the seat claim that the request created. Store it with your record of the
    /// member who occupies the seat, to unclaim or associate the seat later.
    ///
    /// [seatClaimId](https://developer.apple.com/documentation/appstoreserverapi/seatclaimid)
    pub seat_claim_id: Option<Uuid>,
}
