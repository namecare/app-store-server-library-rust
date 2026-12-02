use serde::{Deserialize, Serialize};

use crate::models::advanced_commerce_bundle_item::AdvancedCommerceBundleItem;
use crate::models::advanced_commerce_offer_info::AdvancedCommerceOfferInfo;
use crate::models::advanced_commerce_partner::AdvancedCommercePartner;
use crate::models::advanced_commerce_price_increase_info::AdvancedCommercePriceIncreaseInfo;
use crate::models::advanced_commerce_seat_price_tier::AdvancedCommerceSeatPriceTier;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceRenewalItem {
    #[serde(rename = "SKU")]
    pub sku: Option<String>,

    /// The individual item in a bundle subscription.
    ///
    /// [advancedCommerceBundleItem](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercebundleitem)
    pub bundle_item: Option<AdvancedCommerceBundleItem>,

    pub description: Option<String>,

    pub display_name: Option<String>,

    pub offer: Option<AdvancedCommerceOfferInfo>,

    /// The partners or creators for the item.
    ///
    /// [advancedCommercePartners](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercepartners)
    pub partners: Option<Vec<AdvancedCommercePartner>>,

    pub price: Option<i64>,

    /// Information about a price increase for the item.
    ///
    /// [advancedCommercePriceIncreaseInfo](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercepriceincreaseinfo)
    pub price_increase_info: Option<AdvancedCommercePriceIncreaseInfo>,

    /// The seat price tiers that apply at renewal for a multiseat subscription item, ordered from the most expensive tier to the least expensive.
    ///
    /// Multiseat purchases with the Advanced Commerce API are only available in the sandbox environment.
    ///
    /// [advancedCommerceSeatPriceTiers](https://developer.apple.com/documentation/appstoreserverapi/advancedcommerceseatpricetiers)
    pub seat_renewal_price_tiers: Option<Vec<AdvancedCommerceSeatPriceTier>>,
}
