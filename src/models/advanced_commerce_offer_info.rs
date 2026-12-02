use serde::{Deserialize, Serialize};

use crate::models::advanced_commerce_offer_period::AdvancedCommerceOfferPeriod;
use crate::models::advanced_commerce_offer_reason::AdvancedCommerceOfferReason;

/// An offer for an Advanced Commerce item, as it appears in decoded transaction and renewal data.
///
/// Every field is optional: offers created with version 2 requests carry no `reason`.
///
/// [advancedCommerceOffer](https://developer.apple.com/documentation/appstoreserverapi/advancedcommerceoffer)
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceOfferInfo {
    /// [advancedCommerceOfferPeriod](https://developer.apple.com/documentation/appstoreserverapi/advancedcommerceofferperiod)
    pub period: Option<AdvancedCommerceOfferPeriod>,

    /// [advancedCommercePeriodCount](https://developer.apple.com/documentation/appstoreserverapi/advancedcommerceperiodcount)
    pub period_count: Option<i32>,

    /// [advancedCommerceOfferPrice](https://developer.apple.com/documentation/appstoreserverapi/advancedcommerceofferprice)
    pub price: Option<i64>,

    /// [advancedCommerceReason](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercereason)
    pub reason: Option<AdvancedCommerceOfferReason>,
}
