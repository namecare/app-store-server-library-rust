use serde::{Deserialize, Serialize};

use crate::models::advanced_commerce_in_app_request::AdvancedCommerceInAppRequest;
use crate::models::advanced_commerce_in_app_request_operation::AdvancedCommerceInAppRequestOperation;
use crate::models::advanced_commerce_in_app_request_version::AdvancedCommerceInAppRequestVersion;
use crate::models::advanced_commerce_period::AdvancedCommercePeriod;
use crate::models::advanced_commerce_request_info::AdvancedCommerceRequestInfo;
use crate::models::advanced_commerce_subscription_create_item::AdvancedCommerceSubscriptionCreateItem;
use crate::models::helper_validation_utils::{validate_items, ValidationError};

/// The request data your app provides when a customer purchases an auto-renewable subscription (version 2).
///
/// [SubscriptionCreateRequest](https://developer.apple.com/documentation/advancedcommerceapi/subscriptioncreaterequest)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceSubscriptionCreateRequest {
    /// The operation type for this request. Value: CREATE_SUBSCRIPTION
    #[serde(default = "default_operation")]
    pub operation: AdvancedCommerceInAppRequestOperation,

    /// The version of this request. Value: 2
    ///
    /// [version](https://developer.apple.com/documentation/advancedcommerceapi/version)
    #[serde(default = "default_version")]
    pub version: AdvancedCommerceInAppRequestVersion,

    /// [currency](https://developer.apple.com/documentation/advancedcommerceapi/currency)
    pub currency: String,

    /// [displayName](https://developer.apple.com/documentation/advancedcommerceapi/displayname)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,

    /// [SubscriptionCreateItem](https://developer.apple.com/documentation/advancedcommerceapi/subscriptioncreateitem)
    pub items: Vec<AdvancedCommerceSubscriptionCreateItem>,

    /// [period](https://developer.apple.com/documentation/advancedcommerceapi/period)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<AdvancedCommercePeriod>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub principal_app_apple_id: Option<i64>,

    /// [requestInfo](https://developer.apple.com/documentation/advancedcommerceapi/requestinfo)
    pub request_info: AdvancedCommerceRequestInfo,

    /// [storefront](https://developer.apple.com/documentation/advancedcommerceapi/storefront)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub storefront: Option<String>,

    /// [taxCode](https://developer.apple.com/documentation/advancedcommerceapi/taxcode)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_code: Option<String>,
}

impl AdvancedCommerceSubscriptionCreateRequest {
    pub fn new(
        currency: String,
        items: Vec<AdvancedCommerceSubscriptionCreateItem>,
        request_info: AdvancedCommerceRequestInfo,
    ) -> Result<Self, ValidationError> {
        Ok(Self {
            operation: default_operation(),
            version: default_version(),
            currency,
            display_name: None,
            items: validate_items(items)?,
            period: None,
            principal_app_apple_id: None,
            request_info,
            storefront: None,
            tax_code: None,
        })
    }

    pub fn with_display_name(mut self, display_name: String) -> Self {
        self.display_name = Some(display_name);
        self
    }

    pub fn with_period(mut self, period: AdvancedCommercePeriod) -> Self {
        self.period = Some(period);
        self
    }

    pub fn with_principal_app_apple_id(mut self, principal_app_apple_id: i64) -> Self {
        self.principal_app_apple_id = Some(principal_app_apple_id);
        self
    }

    pub fn with_storefront(mut self, storefront: String) -> Self {
        self.storefront = Some(storefront);
        self
    }

    pub fn with_tax_code(mut self, tax_code: String) -> Self {
        self.tax_code = Some(tax_code);
        self
    }
}

impl AdvancedCommerceInAppRequest for AdvancedCommerceSubscriptionCreateRequest {}

fn default_operation() -> AdvancedCommerceInAppRequestOperation {
    AdvancedCommerceInAppRequestOperation::CreateSubscription
}

fn default_version() -> AdvancedCommerceInAppRequestVersion {
    AdvancedCommerceInAppRequestVersion::V2
}
