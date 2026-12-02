use serde::{Deserialize, Serialize};

/// A price per seat, and the number of seats at that price, in a subscription that a customer buys as a multiseat purchase.
///
/// [MultiSeatPriceTier](https://developer.apple.com/documentation/appstoreserverapi/multiseatpricetier)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MultiSeatPriceTier {
    /// The price per seat, in milliunits of the currency, for this tier.
    ///
    /// [tierPrice](https://developer.apple.com/documentation/appstoreserverapi/tierprice)
    pub price: Option<i64>,

    /// The number of seats at this tier’s price.
    ///
    /// [tierQuantity](https://developer.apple.com/documentation/appstoreserverapi/tierquantity)
    pub quantity: Option<i32>,
}
