use serde::{Deserialize, Serialize};

use crate::models::advanced_commerce_seat_price_tier::AdvancedCommerceSeatPriceTier;
use crate::models::helper_validation_utils::{validate_sku, ValidationError};

/// The data your app provides to change a subscription price (version 2).
///
/// Provide either `price` or `seat_price_tiers`. For a multiseat purchase, provide the complete
/// set of new tiers; they replace all of the item's existing tiers. Multiseat purchases are only
/// available in the sandbox environment.
///
/// [SubscriptionPriceChangeItem](https://developer.apple.com/documentation/advancedcommerceapi/subscriptionpricechangeitem)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceSubscriptionPriceChangeItem {
    /// [SKU](https://developer.apple.com/documentation/advancedcommerceapi/sku)
    #[serde(rename = "SKU")]
    pub sku: String,

    /// The new price of the item, in milliunits.
    ///
    /// [price](https://developer.apple.com/documentation/advancedcommerceapi/price)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<i64>,

    /// The new volume price tiers for a multiseat item, from the most expensive tier to the
    /// least expensive.
    ///
    /// [SeatPriceTier](https://developer.apple.com/documentation/advancedcommerceapi/seatpricetier)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seat_price_tiers: Option<Vec<AdvancedCommerceSeatPriceTier>>,
}

impl AdvancedCommerceSubscriptionPriceChangeItem {
    /// Creates an item that changes the price of a single-seat item.
    pub fn with_price(sku: String, price: i64) -> Result<Self, ValidationError> {
        Ok(Self {
            sku: validate_sku(&sku)?,
            price: Some(price),
            seat_price_tiers: None,
        })
    }

    /// Creates an item that replaces the volume price tiers of a multiseat item.
    pub fn with_seat_price_tiers(
        sku: String,
        seat_price_tiers: Vec<AdvancedCommerceSeatPriceTier>,
    ) -> Result<Self, ValidationError> {
        Ok(Self {
            sku: validate_sku(&sku)?,
            price: None,
            seat_price_tiers: Some(seat_price_tiers),
        })
    }
}
