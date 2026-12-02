use serde::{Deserialize, Serialize};

/// An individual item in an Advanced Commerce bundle subscription.
///
/// [advancedCommerceBundleItem](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercebundleitem)
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceBundleItem {
    /// The SKU of the item.
    ///
    /// [advancedCommerceSKU](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercesku)
    #[serde(rename = "SKU")]
    pub sku: Option<String>,

    /// The description of the item.
    ///
    /// [advancedCommerceDescription](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercedescription)
    pub description: Option<String>,

    /// The display name of the item.
    ///
    /// [advancedCommerceDisplayName](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercedisplayname)
    pub display_name: Option<String>,

    /// The price of the item, in milliunits.
    ///
    /// [advancedCommercePrice](https://developer.apple.com/documentation/appstoreserverapi/advancedcommerceprice)
    pub price: Option<i64>,

    /// The tax code of the item.
    ///
    /// [advancedCommerceTaxCode](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercetaxcode)
    pub tax_code: Option<String>,
}
