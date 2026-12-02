use serde::{Deserialize, Serialize};

use crate::models::advanced_commerce_request_info::AdvancedCommerceRequestInfo;
use crate::models::advanced_commerce_subscription_migrate_item::AdvancedCommerceSubscriptionMigrateItem;
use crate::models::helper_validation_utils::{validate_items, ValidationError};

/// The request body you use to migrate a subscription to the Advanced Commerce API (version 2).
///
/// [SubscriptionMigrateRequest](https://developer.apple.com/documentation/advancedcommerceapi/subscriptionmigraterequest)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceSubscriptionMigrateRequest {
    /// [description](https://developer.apple.com/documentation/advancedcommerceapi/description)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// [displayName](https://developer.apple.com/documentation/advancedcommerceapi/displayname)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,

    /// [SubscriptionMigrateItem](https://developer.apple.com/documentation/advancedcommerceapi/subscriptionmigrateitem)
    pub items: Vec<AdvancedCommerceSubscriptionMigrateItem>,

    /// The items the subscription renews with, if they differ from `items`.
    ///
    /// [SubscriptionMigrateItem](https://developer.apple.com/documentation/advancedcommerceapi/subscriptionmigrateitem)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub renewal_items: Option<Vec<AdvancedCommerceSubscriptionMigrateItem>>,

    /// [requestInfo](https://developer.apple.com/documentation/advancedcommerceapi/requestinfo)
    pub request_info: AdvancedCommerceRequestInfo,

    /// [storefront](https://developer.apple.com/documentation/advancedcommerceapi/storefront)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub storefront: Option<String>,

    /// [targetProductId](https://developer.apple.com/documentation/advancedcommerceapi/targetproductid)
    pub target_product_id: String,

    /// [taxCode](https://developer.apple.com/documentation/advancedcommerceapi/taxcode)
    pub tax_code: String,
}

impl AdvancedCommerceSubscriptionMigrateRequest {
    pub fn new(
        items: Vec<AdvancedCommerceSubscriptionMigrateItem>,
        request_info: AdvancedCommerceRequestInfo,
        target_product_id: String,
        tax_code: String,
    ) -> Result<Self, ValidationError> {
        Ok(Self {
            description: None,
            display_name: None,
            items: validate_items(items)?,
            renewal_items: None,
            request_info,
            storefront: None,
            target_product_id,
            tax_code,
        })
    }

    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    pub fn with_display_name(mut self, display_name: String) -> Self {
        self.display_name = Some(display_name);
        self
    }

    pub fn with_renewal_items(
        mut self,
        renewal_items: Vec<AdvancedCommerceSubscriptionMigrateItem>,
    ) -> Result<Self, ValidationError> {
        self.renewal_items = Some(validate_items(renewal_items)?);
        Ok(self)
    }

    pub fn with_storefront(mut self, storefront: String) -> Self {
        self.storefront = Some(storefront);
        self
    }
}
