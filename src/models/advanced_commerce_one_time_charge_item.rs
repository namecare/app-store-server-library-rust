use serde::{Deserialize, Serialize};

use crate::models::advanced_commerce_partner::AdvancedCommercePartner;

/// The details of a one-time charge product (version 2).
///
/// [OneTimeChargeItem](https://developer.apple.com/documentation/advancedcommerceapi/onetimechargeitem)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceOneTimeChargeItem {
    /// The product identifier.
    ///
    /// [SKU](https://developer.apple.com/documentation/advancedcommerceapi/sku)
    #[serde(rename = "SKU")]
    pub sku: String,

    /// A description of the product that doesn't display to customers.
    ///
    /// [description](https://developer.apple.com/documentation/advancedcommerceapi/description)
    pub description: String,

    /// The product name, suitable for display to customers.
    ///
    /// [displayName](https://developer.apple.com/documentation/advancedcommerceapi/displayname)
    pub display_name: String,

    /// The price, in milliunits of the currency, of the one-time charge product.
    ///
    /// [price](https://developer.apple.com/documentation/advancedcommerceapi/price)
    pub price: i64,

    /// The mini app partners for the item.
    ///
    /// [Partner](https://developer.apple.com/documentation/advancedcommerceapi/partner)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partners: Option<Vec<AdvancedCommercePartner>>,

    /// [taxCode](https://developer.apple.com/documentation/advancedcommerceapi/taxcode)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_code: Option<String>,
}

impl AdvancedCommerceOneTimeChargeItem {
    pub fn new(sku: String, description: String, display_name: String, price: i64) -> Self {
        Self {
            sku,
            description,
            display_name,
            price,
            partners: None,
            tax_code: None,
        }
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
