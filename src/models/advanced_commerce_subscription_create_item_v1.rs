use serde::{Deserialize, Serialize};

use crate::models::advanced_commerce_offer_v1::AdvancedCommerceOfferV1;

/// The data that describes a subscription item.
///
/// [AdvancedCommerceSubscriptionCreateItemV1](https://developer.apple.com/documentation/advancedcommerceapi/subscriptioncreateitemv1)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceSubscriptionCreateItemV1 {
    /// The item's product identifier, which you define.
    ///
    /// [SKU](https://developer.apple.com/documentation/advancedcommerceapi/sku)
    #[serde(rename = "SKU")]
    pub sku: String,

    /// A description of the product.
    ///
    /// [Description](https://developer.apple.com/documentation/advancedcommerceapi/description)
    pub description: String,

    /// The product name, suitable for display to customers.
    ///
    /// [Display Name](https://developer.apple.com/documentation/advancedcommerceapi/displayname)
    pub display_name: String,

    /// The price in milliunits.
    ///
    /// [Price](https://developer.apple.com/documentation/advancedcommerceapi/price)
    pub price: i64,

    /// An offer for the subscription.
    ///
    /// [AdvancedCommerceOfferV1](https://developer.apple.com/documentation/advancedcommerceapi/offerv1)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offer: Option<AdvancedCommerceOfferV1>,
}

impl AdvancedCommerceSubscriptionCreateItemV1 {
    pub fn new(sku: String, description: String, display_name: String, price: i64) -> Self {
        Self {
            sku,
            description,
            display_name,
            price,
            offer: None,
        }
    }

    pub fn with_offer(mut self, offer: AdvancedCommerceOfferV1) -> Self {
        self.offer = Some(offer);
        self
    }
}
