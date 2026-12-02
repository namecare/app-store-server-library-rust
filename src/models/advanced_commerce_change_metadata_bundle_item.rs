use serde::{Deserialize, Serialize};

/// An item of a bundle in a subscription change metadata item (version 2).
///
/// [ChangeMetadataBundleItem](https://developer.apple.com/documentation/advancedcommerceapi/changemetadatabundleitem)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceChangeMetadataBundleItem {
    /// A new SKU for the bundle item.
    ///
    /// [SKU](https://developer.apple.com/documentation/advancedcommerceapi/sku)
    #[serde(rename = "SKU", skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,

    /// The bundle item's current SKU.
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
}

impl AdvancedCommerceChangeMetadataBundleItem {
    pub fn new(current_sku: String) -> Self {
        Self {
            sku: None,
            current_sku,
            description: None,
            display_name: None,
        }
    }

    pub fn with_sku(mut self, sku: String) -> Self {
        self.sku = Some(sku);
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
}
