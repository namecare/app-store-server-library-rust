use serde::{Deserialize, Serialize};

use crate::models::multi_seat_price_tier::MultiSeatPriceTier;

/// Information about the seats in the next renewal of a subscription that renews as a multiseat purchase.
///
/// [RenewalMultiSeatInfo](https://developer.apple.com/documentation/appstoreserverapi/renewalmultiseatinfo)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RenewalMultiSeatInfo {
    /// An array of price tiers, each containing a price per seat and the number of seats at that price for the next renewal.
    ///
    /// [MultiSeatPriceTier](https://developer.apple.com/documentation/appstoreserverapi/multiseatpricetier)
    pub renewal_price_tiers: Option<Vec<MultiSeatPriceTier>>,
}
