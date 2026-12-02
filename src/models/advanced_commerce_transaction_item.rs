use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_with::formats::Flexible;
use serde_with::TimestampMilliSeconds;

use crate::models::advanced_commerce_bundle_item::AdvancedCommerceBundleItem;
use crate::models::advanced_commerce_offer_info::AdvancedCommerceOfferInfo;
use crate::models::advanced_commerce_partner::AdvancedCommercePartner;
use crate::models::advanced_commerce_refund::AdvancedCommerceRefund;
use crate::models::advanced_commerce_seat_price_tier::AdvancedCommerceSeatPriceTier;

#[serde_with::serde_as]
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
/// [AdvancedCommerceTransactionItem](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercetransactionitem)
pub struct AdvancedCommerceTransactionItem {
    /// The SKU of the item.
    ///
    /// [SKU](https://developer.apple.com/documentation/advancedcommerceapi/sku)
    #[serde(rename = "SKU")]
    pub sku: Option<String>,

    /// The individual item in a bundle subscription.
    ///
    /// [advancedCommerceBundleItem](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercebundleitem)
    pub bundle_item: Option<AdvancedCommerceBundleItem>,

    /// The new description for the item.
    ///
    /// [Description](https://developer.apple.com/documentation/advancedcommerceapi/description)
    pub description: Option<String>,

    /// The display name for the item.
    ///
    /// [Display Name](https://developer.apple.com/documentation/advancedcommerceapi/displayname)
    pub display_name: Option<String>,

    /// An offer for the item.
    ///
    /// [advancedCommerceOffer](https://developer.apple.com/documentation/appstoreserverapi/advancedcommerceoffer)
    pub offer: Option<AdvancedCommerceOfferInfo>,

    /// The partners or creators for the item.
    ///
    /// [advancedCommercePartners](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercepartners)
    pub partners: Option<Vec<AdvancedCommercePartner>>,

    /// The price in milliunits.
    ///
    /// [Price](https://developer.apple.com/documentation/advancedcommerceapi/price)
    pub price: Option<i64>,

    pub refunds: Option<Vec<AdvancedCommerceRefund>>,

    #[serde_as(as = "Option<TimestampMilliSeconds<String, Flexible>>")]
    pub revocation_date: Option<DateTime<Utc>>,

    /// The seat price tiers for a multiseat subscription item, ordered from the most expensive tier to the least expensive.
    ///
    /// Multiseat purchases with the Advanced Commerce API are only available in the sandbox environment.
    ///
    /// [advancedCommerceSeatPriceTiers](https://developer.apple.com/documentation/appstoreserverapi/advancedcommerceseatpricetiers)
    pub seat_price_tiers: Option<Vec<AdvancedCommerceSeatPriceTier>>,
}
