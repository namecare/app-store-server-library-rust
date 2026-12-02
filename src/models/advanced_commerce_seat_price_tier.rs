use serde::{Deserialize, Serialize};

/// A volume price tier for a subscription item that a customer buys as a multiseat purchase.
///
/// Used both in Advanced Commerce API requests and in decoded transaction and renewal data.
/// In a request, `seatPriceTiers` contains from one to five tiers, from the most expensive
/// price per seat to the least expensive; every tier except the last has a `maximumSeatQuantity`.
///
/// Multiseat purchases are only available in the sandbox environment.
///
/// [SeatPriceTier](https://developer.apple.com/documentation/advancedcommerceapi/seatpricetier)
/// [advancedCommerceSeatPriceTier](https://developer.apple.com/documentation/appstoreserverapi/advancedcommerceseatpricetier)
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceSeatPriceTier {
    /// The number of seats in the tier. Absent for the last tier, which has no upper limit.
    ///
    /// This is the number of seats in the tier, not the position of the tier's last seat.
    ///
    /// [advancedCommerceMaximumSeatQuantity](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercemaximumseatquantity)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum_seat_quantity: Option<i32>,

    /// The price per seat, in milliunits of the currency, for the tier. Required in requests.
    ///
    /// [price](https://developer.apple.com/documentation/advancedcommerceapi/price)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<i64>,
}

impl AdvancedCommerceSeatPriceTier {
    /// Creates a tier with no upper limit, suitable as the last (or only) tier of a request.
    pub fn new(price: i64) -> Self {
        Self {
            maximum_seat_quantity: None,
            price: Some(price),
        }
    }

    pub fn with_maximum_seat_quantity(mut self, maximum_seat_quantity: i32) -> Self {
        self.maximum_seat_quantity = Some(maximum_seat_quantity);
        self
    }
}
