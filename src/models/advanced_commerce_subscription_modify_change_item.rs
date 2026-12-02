use serde::{Deserialize, Serialize};

use crate::models::advanced_commerce_modify_bundle_item::AdvancedCommerceModifyBundleItem;
use crate::models::advanced_commerce_offer::AdvancedCommerceOffer;
use crate::models::advanced_commerce_partner::AdvancedCommercePartner;
use crate::models::advanced_commerce_period::AdvancedCommercePeriod;
use crate::models::advanced_commerce_seat_price_tier::AdvancedCommerceSeatPriceTier;

/// The data your app provides to change an item of an auto-renewable subscription (version 2).
///
/// Provide either `price` or `seat_price_tiers`. To add seats to a multiseat purchase, omit `sku`,
/// re-declare the item's current values including its `seat_price_tiers` and `period`, set
/// `final_quantity` to the total number of seats after the addition, and make it the only change
/// in an `IMMEDIATELY` effective request. Multiseat purchases are only available in the sandbox
/// environment.
///
/// [SubscriptionModifyChangeItem](https://developer.apple.com/documentation/advancedcommerceapi/subscriptionmodifychangeitem)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceSubscriptionModifyChangeItem {
    /// A new SKU for the item. Omit to keep the `current_sku`, for example when you add seats.
    /// When you provide it, it needs to differ from the `current_sku`.
    ///
    /// [SKU](https://developer.apple.com/documentation/advancedcommerceapi/sku)
    #[serde(rename = "SKU", skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,

    /// [ModifyBundleItem](https://developer.apple.com/documentation/advancedcommerceapi/modifybundleitem)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bundle_items: Option<Vec<AdvancedCommerceModifyBundleItem>>,

    /// The item's current SKU.
    ///
    /// [SKU](https://developer.apple.com/documentation/advancedcommerceapi/sku)
    #[serde(rename = "currentSKU")]
    pub current_sku: String,

    /// [description](https://developer.apple.com/documentation/advancedcommerceapi/description)
    pub description: String,

    /// [displayName](https://developer.apple.com/documentation/advancedcommerceapi/displayname)
    pub display_name: String,

    /// The total number of seats for a multiseat item after the change.
    /// Provide it together with `seat_price_tiers`.
    ///
    /// [finalQuantity](https://developer.apple.com/documentation/advancedcommerceapi/finalquantity)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub final_quantity: Option<i32>,

    /// [Offer](https://developer.apple.com/documentation/advancedcommerceapi/offer)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offer: Option<AdvancedCommerceOffer>,

    /// [Partner](https://developer.apple.com/documentation/advancedcommerceapi/partner)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partners: Option<Vec<AdvancedCommercePartner>>,

    /// [period](https://developer.apple.com/documentation/advancedcommerceapi/period)
    pub period: AdvancedCommercePeriod,

    /// The price of the item, in milliunits. Provide either `price` or `seat_price_tiers`.
    ///
    /// [price](https://developer.apple.com/documentation/advancedcommerceapi/price)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<i64>,

    /// The volume price tiers for a multiseat item, from the most expensive tier to the least
    /// expensive. Provide either `price` or `seat_price_tiers`.
    ///
    /// [SeatPriceTier](https://developer.apple.com/documentation/advancedcommerceapi/seatpricetier)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seat_price_tiers: Option<Vec<AdvancedCommerceSeatPriceTier>>,

    /// [taxCode](https://developer.apple.com/documentation/advancedcommerceapi/taxcode)
    pub tax_code: String,

    /// [transactionId](https://developer.apple.com/documentation/advancedcommerceapi/transactionid)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
}

impl AdvancedCommerceSubscriptionModifyChangeItem {
    /// Creates a change item without a price. Set either a price with [`Self::with_price`] or
    /// multiseat pricing with [`Self::with_seat_price_tiers`].
    pub fn new(
        current_sku: String,
        description: String,
        display_name: String,
        period: AdvancedCommercePeriod,
        tax_code: String,
    ) -> Self {
        Self {
            sku: None,
            bundle_items: None,
            current_sku,
            description,
            display_name,
            final_quantity: None,
            offer: None,
            partners: None,
            period,
            price: None,
            seat_price_tiers: None,
            tax_code,
            transaction_id: None,
        }
    }

    pub fn with_sku(mut self, sku: String) -> Self {
        self.sku = Some(sku);
        self
    }

    pub fn with_price(mut self, price: i64) -> Self {
        self.price = Some(price);
        self
    }

    /// Sets the volume price tiers and the total number of seats after the change.
    pub fn with_seat_price_tiers(
        mut self,
        seat_price_tiers: Vec<AdvancedCommerceSeatPriceTier>,
        final_quantity: i32,
    ) -> Self {
        self.seat_price_tiers = Some(seat_price_tiers);
        self.final_quantity = Some(final_quantity);
        self
    }

    pub fn with_bundle_items(mut self, bundle_items: Vec<AdvancedCommerceModifyBundleItem>) -> Self {
        self.bundle_items = Some(bundle_items);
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

    pub fn with_transaction_id(mut self, transaction_id: String) -> Self {
        self.transaction_id = Some(transaction_id);
        self
    }
}
