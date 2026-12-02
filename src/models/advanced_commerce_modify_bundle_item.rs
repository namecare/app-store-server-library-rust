use serde::{Deserialize, Serialize};

/// An item of a bundle in a subscription modify change item (version 2).
///
/// [ModifyBundleItem](https://developer.apple.com/documentation/advancedcommerceapi/modifybundleitem)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceModifyBundleItem {
    /// A new SKU for the bundle item. Omit to keep the `currentSKU`.
    ///
    /// [SKU](https://developer.apple.com/documentation/advancedcommerceapi/sku)
    #[serde(rename = "SKU", skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_apple_id: Option<i64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub apple_product_id: Option<String>,

    /// The bundle item's current SKU.
    ///
    /// [SKU](https://developer.apple.com/documentation/advancedcommerceapi/sku)
    #[serde(rename = "currentSKU")]
    pub current_sku: String,

    /// [description](https://developer.apple.com/documentation/advancedcommerceapi/description)
    pub description: String,

    /// [displayName](https://developer.apple.com/documentation/advancedcommerceapi/displayname)
    pub display_name: String,

    /// [transactionId](https://developer.apple.com/documentation/advancedcommerceapi/transactionid)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_transaction_id: Option<String>,

    /// [price](https://developer.apple.com/documentation/advancedcommerceapi/price)
    pub price: i64,

    /// [taxCode](https://developer.apple.com/documentation/advancedcommerceapi/taxcode)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_code: Option<String>,
}

impl AdvancedCommerceModifyBundleItem {
    pub fn new(current_sku: String, description: String, display_name: String, price: i64) -> Self {
        Self {
            sku: None,
            app_apple_id: None,
            apple_product_id: None,
            current_sku,
            description,
            display_name,
            previous_transaction_id: None,
            price,
            tax_code: None,
        }
    }

    pub fn with_sku(mut self, sku: String) -> Self {
        self.sku = Some(sku);
        self
    }

    pub fn with_app_apple_id(mut self, app_apple_id: i64) -> Self {
        self.app_apple_id = Some(app_apple_id);
        self
    }

    pub fn with_apple_product_id(mut self, apple_product_id: String) -> Self {
        self.apple_product_id = Some(apple_product_id);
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
