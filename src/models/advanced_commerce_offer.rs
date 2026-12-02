use serde::{Deserialize, Serialize};

use crate::models::advanced_commerce_offer_period::AdvancedCommerceOfferPeriod;

/// A discount offer for an auto-renewable subscription item (version 2 requests).
///
/// [Offer](https://developer.apple.com/documentation/advancedcommerceapi/offer)
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceOffer {
    /// The period of the offer.
    ///
    /// [period](https://developer.apple.com/documentation/advancedcommerceapi/offer)
    pub period: AdvancedCommerceOfferPeriod,

    /// The number of periods the offer is active.
    pub period_count: i32,

    /// The offer price, in milliunits.
    ///
    /// [price](https://developer.apple.com/documentation/advancedcommerceapi/price)
    pub price: i64,
}

impl AdvancedCommerceOffer {
    pub fn new(period: AdvancedCommerceOfferPeriod, period_count: i32, price: i64) -> Self {
        Self {
            period,
            period_count,
            price,
        }
    }
}
