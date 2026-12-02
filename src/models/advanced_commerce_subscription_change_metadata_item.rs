use serde::{Deserialize, Serialize};

use crate::models::advanced_commerce_change_metadata_bundle_item::AdvancedCommerceChangeMetadataBundleItem;
use crate::models::advanced_commerce_partner::AdvancedCommercePartner;

/// The metadata to change for an item of a subscription (version 2).
///
/// [SubscriptionChangeMetadataItem](https://developer.apple.com/documentation/advancedcommerceapi/subscriptionchangemetadataitem)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceSubscriptionChangeMetadataItem {
    /// The new SKU of the item.
    ///
    /// [SKU](https://developer.apple.com/documentation/advancedcommerceapi/sku)
    #[serde(rename = "SKU", skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,

    /// [ChangeMetadataBundleItem](https://developer.apple.com/documentation/advancedcommerceapi/changemetadatabundleitem)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bundle_items: Option<Vec<AdvancedCommerceChangeMetadataBundleItem>>,

    /// The item's current SKU.
    ///
    /// [SKU](https://developer.apple.com/documentation/advancedcommerceapi/sku)
    #[serde(rename = "currentSKU")]
    pub current_sku: String,

    /// [description](https://developer.apple.com/documentation/advancedcommerceapi/description)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// [displayName](https://developer.apple.com/documentation/advancedcommerceapi/displayname)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,

    /// [Partner](https://developer.apple.com/documentation/advancedcommerceapi/partner)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partners: Option<Vec<AdvancedCommercePartner>>,

    /// [taxCode](https://developer.apple.com/documentation/advancedcommerceapi/taxcode)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_code: Option<String>,
}

impl AdvancedCommerceSubscriptionChangeMetadataItem {
    pub fn new(current_sku: String) -> Self {
        Self {
            sku: None,
            bundle_items: None,
            current_sku,
            description: None,
            display_name: None,
            partners: None,
            tax_code: None,
        }
    }

    pub fn with_sku(mut self, sku: String) -> Self {
        self.sku = Some(sku);
        self
    }

    pub fn with_bundle_items(mut self, bundle_items: Vec<AdvancedCommerceChangeMetadataBundleItem>) -> Self {
        self.bundle_items = Some(bundle_items);
        self
    }

    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    pub fn with_display_name(mut self, display_name: String) -> Self {
        self.display_name = Some(display_name);
        self
    }

    pub fn with_partners(mut self, partners: Vec<AdvancedCommercePartner>) -> Self {
        self.partners = Some(partners);
        self
    }

    pub fn with_tax_code(mut self, tax_code: String) -> Self {
        self.tax_code = Some(tax_code);
        self
    }
}
