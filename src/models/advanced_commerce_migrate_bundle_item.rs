use serde::{Deserialize, Serialize};

/// An item of a bundle in a subscription migrate item (version 2).
///
/// [MigrateBundleItem](https://developer.apple.com/documentation/advancedcommerceapi/migratebundleitem)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceMigrateBundleItem {
    /// [SKU](https://developer.apple.com/documentation/advancedcommerceapi/sku)
    #[serde(rename = "SKU")]
    pub sku: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_apple_id: Option<i64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub apple_product_id: Option<String>,

    /// [description](https://developer.apple.com/documentation/advancedcommerceapi/description)
    pub description: String,

    /// [displayName](https://developer.apple.com/documentation/advancedcommerceapi/displayname)
    pub display_name: String,

    /// [price](https://developer.apple.com/documentation/advancedcommerceapi/price)
    pub price: i64,

    /// [taxCode](https://developer.apple.com/documentation/advancedcommerceapi/taxcode)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_code: Option<String>,
}

impl AdvancedCommerceMigrateBundleItem {
    pub fn new(sku: String, description: String, display_name: String, price: i64) -> Self {
        Self {
            sku,
            app_apple_id: None,
            apple_product_id: None,
            description,
            display_name,
            price,
            tax_code: None,
        }
    }

    pub fn with_app_apple_id(mut self, app_apple_id: i64) -> Self {
        self.app_apple_id = Some(app_apple_id);
        self
    }

    pub fn with_apple_product_id(mut self, apple_product_id: String) -> Self {
        self.apple_product_id = Some(apple_product_id);
        self
    }

    pub fn with_tax_code(mut self, tax_code: String) -> Self {
        self.tax_code = Some(tax_code);
        self
    }
}
