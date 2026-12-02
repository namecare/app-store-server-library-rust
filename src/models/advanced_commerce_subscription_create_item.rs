use serde::{Deserialize, Serialize};

use crate::models::advanced_commerce_create_bundle_item::AdvancedCommerceCreateBundleItem;
use crate::models::advanced_commerce_offer::AdvancedCommerceOffer;
use crate::models::advanced_commerce_partner::AdvancedCommercePartner;
use crate::models::advanced_commerce_period::AdvancedCommercePeriod;
use crate::models::advanced_commerce_seat_price_tier::AdvancedCommerceSeatPriceTier;

/// The data that describes a subscription item (version 2).
///
/// Provide either `price` or `seat_price_tiers`. To sell the item as a multiseat purchase,
/// provide one to five `seat_price_tiers` together with `final_quantity`, and no `price`.
/// A multiseat item can't include `bundle_items`. Multiseat purchases are only available in the
/// sandbox environment.
///
/// [SubscriptionCreateItem](https://developer.apple.com/documentation/advancedcommerceapi/subscriptioncreateitem)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceSubscriptionCreateItem {
    /// The item's product identifier, which you define.
    ///
    /// [SKU](https://developer.apple.com/documentation/advancedcommerceapi/sku)
    #[serde(rename = "SKU")]
    pub sku: String,

    /// The items of a bundle. Only the sandbox environment supports bundle items.
    ///
    /// [BundleItem](https://developer.apple.com/documentation/advancedcommerceapi/bundleitem)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bundle_items: Option<Vec<AdvancedCommerceCreateBundleItem>>,

    /// [description](https://developer.apple.com/documentation/advancedcommerceapi/description)
    pub description: String,

    /// [displayName](https://developer.apple.com/documentation/advancedcommerceapi/displayname)
    pub display_name: String,

    /// The number of seats for an item that a customer buys as a multiseat purchase.
    /// Provide it together with `seat_price_tiers`.
    ///
    /// [finalQuantity](https://developer.apple.com/documentation/advancedcommerceapi/finalquantity)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub final_quantity: Option<i32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_unbundleable: Option<bool>,

    /// [Offer](https://developer.apple.com/documentation/advancedcommerceapi/offer)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offer: Option<AdvancedCommerceOffer>,

    /// [Partner](https://developer.apple.com/documentation/advancedcommerceapi/partner)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partners: Option<Vec<AdvancedCommercePartner>>,

    /// [period](https://developer.apple.com/documentation/advancedcommerceapi/period)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<AdvancedCommercePeriod>,

    /// [transactionId](https://developer.apple.com/documentation/advancedcommerceapi/transactionid)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_transaction_id: Option<String>,

    /// The price of the item, in milliunits. Provide either `price` or `seat_price_tiers`.
    ///
    /// [price](https://developer.apple.com/documentation/advancedcommerceapi/price)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<i64>,

    /// The volume price tiers for a multiseat purchase, from the most expensive tier to the
    /// least expensive. Provide either `price` or `seat_price_tiers`.
    ///
    /// [SeatPriceTier](https://developer.apple.com/documentation/advancedcommerceapi/seatpricetier)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seat_price_tiers: Option<Vec<AdvancedCommerceSeatPriceTier>>,

    /// [taxCode](https://developer.apple.com/documentation/advancedcommerceapi/taxcode)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_code: Option<String>,
}

impl AdvancedCommerceSubscriptionCreateItem {
    /// Creates an item without a price. Set either a price with [`Self::with_price`] or
    /// multiseat pricing with [`Self::with_seat_price_tiers`].
    pub fn new(sku: String, description: String, display_name: String) -> Self {
        Self {
            sku,
            bundle_items: None,
            description,
            display_name,
            final_quantity: None,
            is_unbundleable: None,
            offer: None,
            partners: None,
            period: None,
            previous_transaction_id: None,
            price: None,
            seat_price_tiers: None,
            tax_code: None,
        }
    }

    pub fn with_price(mut self, price: i64) -> Self {
        self.price = Some(price);
        self
    }

    /// Sets the volume price tiers and the number of seats for a multiseat purchase.
    pub fn with_seat_price_tiers(
        mut self,
        seat_price_tiers: Vec<AdvancedCommerceSeatPriceTier>,
        final_quantity: i32,
    ) -> Self {
        self.seat_price_tiers = Some(seat_price_tiers);
        self.final_quantity = Some(final_quantity);
        self
    }

    pub fn with_bundle_items(mut self, bundle_items: Vec<AdvancedCommerceCreateBundleItem>) -> Self {
        self.bundle_items = Some(bundle_items);
        self
    }

    pub fn with_is_unbundleable(mut self, is_unbundleable: bool) -> Self {
        self.is_unbundleable = Some(is_unbundleable);
        self
    }

    pub fn with_offer(mut self, offer: AdvancedCommerceOffer) -> Self {
        self.offer = Some(offer);
        self
    }

    pub fn with_partners(mut self, partners: Vec<AdvancedCommercePartner>) -> Self {
        self.partners = Some(partners);
        self
    }

    pub fn with_period(mut self, period: AdvancedCommercePeriod) -> Self {
        self.period = Some(period);
        self
    }

    pub fn with_previous_transaction_id(mut self, previous_transaction_id: String) -> Self {
        self.previous_transaction_id = Some(previous_transaction_id);
        self
    }

    pub fn with_tax_code(mut self, tax_code: String) -> Self {
        self.tax_code = Some(tax_code);
        self
    }
}
