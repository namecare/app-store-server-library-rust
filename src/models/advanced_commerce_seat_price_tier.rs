use serde::{Deserialize, Serialize};

/// A price tier that your app provides for the seats of an Advanced Commerce subscription item.
///
/// Multiseat purchases with the Advanced Commerce API are only available in the sandbox environment.
///
/// [advancedCommerceSeatPriceTier](https://developer.apple.com/documentation/appstoreserverapi/advancedcommerceseatpricetier)
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceSeatPriceTier {
    /// The number of seats in the tier. Absent for the last tier, which has no upper limit.
    ///
    /// This is the number of seats in the tier, not the position of the tier's last seat.
    ///
    /// [advancedCommerceMaximumSeatQuantity](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercemaximumseatquantity)
    pub maximum_seat_quantity: Option<i32>,

    /// The price per seat, in milliunits of the currency, for the tier.
    ///
    /// [advancedCommerceTierPrice](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercetierprice)
    pub price: Option<i64>,
}
