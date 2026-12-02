use serde::{Deserialize, Serialize};

use crate::models::advanced_commerce_migrate_bundle_item::AdvancedCommerceMigrateBundleItem;
use crate::models::advanced_commerce_partner::AdvancedCommercePartner;

/// An item of a subscription to migrate to the Advanced Commerce API (version 2).
///
/// [SubscriptionMigrateItem](https://developer.apple.com/documentation/advancedcommerceapi/subscriptionmigrateitem)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceSubscriptionMigrateItem {
    /// [SKU](https://developer.apple.com/documentation/advancedcommerceapi/sku)
    #[serde(rename = "SKU")]
    pub sku: String,

    /// [MigrateBundleItem](https://developer.apple.com/documentation/advancedcommerceapi/migratebundleitem)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bundle_items: Option<Vec<AdvancedCommerceMigrateBundleItem>>,

    /// [description](https://developer.apple.com/documentation/advancedcommerceapi/description)
    pub description: String,

    /// [displayName](https://developer.apple.com/documentation/advancedcommerceapi/displayname)
    pub display_name: String,

    /// [Partner](https://developer.apple.com/documentation/advancedcommerceapi/partner)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partners: Option<Vec<AdvancedCommercePartner>>,
}

impl AdvancedCommerceSubscriptionMigrateItem {
    pub fn new(sku: String, description: String, display_name: String) -> Self {
        Self {
            sku,
            bundle_items: None,
            description,
            display_name,
            partners: None,
        }
    }

    pub fn with_bundle_items(mut self, bundle_items: Vec<AdvancedCommerceMigrateBundleItem>) -> Self {
        self.bundle_items = Some(bundle_items);
        self
    }

    pub fn with_partners(mut self, partners: Vec<AdvancedCommercePartner>) -> Self {
        self.partners = Some(partners);
        self
    }
}
