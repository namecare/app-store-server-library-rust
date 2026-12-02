use serde::{Deserialize, Serialize};

use crate::models::advanced_commerce_effective::AdvancedCommerceEffective;
use crate::models::advanced_commerce_in_app_request::AdvancedCommerceInAppRequest;
use crate::models::advanced_commerce_in_app_request_operation::AdvancedCommerceInAppRequestOperation;
use crate::models::advanced_commerce_in_app_request_version::AdvancedCommerceInAppRequestVersion;
use crate::models::advanced_commerce_request_info::AdvancedCommerceRequestInfo;
use crate::models::advanced_commerce_subscription_modify_change_item::AdvancedCommerceSubscriptionModifyChangeItem;
use crate::models::helper_validation_utils::{validate_items, ValidationError};

/// The request data your app provides to make changes to an auto-renewable subscription (version 2).
///
/// [SubscriptionModifyInAppRequest](https://developer.apple.com/documentation/advancedcommerceapi/subscriptionmodifyinapprequest)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceSubscriptionModifyInAppRequest {
    /// The operation type for this request. Value: MODIFY_SUBSCRIPTION
    #[serde(default = "default_operation")]
    pub operation: AdvancedCommerceInAppRequestOperation,

    /// The version of this request. Value: 2
    ///
    /// [version](https://developer.apple.com/documentation/advancedcommerceapi/version)
    #[serde(default = "default_version")]
    pub version: AdvancedCommerceInAppRequestVersion,

    /// [SubscriptionModifyChangeItem](https://developer.apple.com/documentation/advancedcommerceapi/subscriptionmodifychangeitem)
    pub change_items: Vec<AdvancedCommerceSubscriptionModifyChangeItem>,

    /// [currency](https://developer.apple.com/documentation/advancedcommerceapi/currency)
    pub currency: String,

    /// [displayName](https://developer.apple.com/documentation/advancedcommerceapi/displayname)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,

    /// [effective](https://developer.apple.com/documentation/advancedcommerceapi/effective)
    pub effective: AdvancedCommerceEffective,

    /// [requestInfo](https://developer.apple.com/documentation/advancedcommerceapi/requestinfo)
    pub request_info: AdvancedCommerceRequestInfo,

    /// [storefront](https://developer.apple.com/documentation/advancedcommerceapi/storefront)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub storefront: Option<String>,

    /// [transactionId](https://developer.apple.com/documentation/advancedcommerceapi/transactionid)
    pub transaction_id: String,
}

impl AdvancedCommerceSubscriptionModifyInAppRequest {
    pub fn new(
        change_items: Vec<AdvancedCommerceSubscriptionModifyChangeItem>,
        currency: String,
        effective: AdvancedCommerceEffective,
        request_info: AdvancedCommerceRequestInfo,
        transaction_id: String,
    ) -> Result<Self, ValidationError> {
        Ok(Self {
            operation: default_operation(),
            version: default_version(),
            change_items: validate_items(change_items)?,
            currency,
            display_name: None,
            effective,
            request_info,
            storefront: None,
            transaction_id,
        })
    }

    pub fn with_display_name(mut self, display_name: String) -> Self {
        self.display_name = Some(display_name);
        self
    }

    pub fn with_storefront(mut self, storefront: String) -> Self {
        self.storefront = Some(storefront);
        self
    }
}

impl AdvancedCommerceInAppRequest for AdvancedCommerceSubscriptionModifyInAppRequest {}

fn default_operation() -> AdvancedCommerceInAppRequestOperation {
    AdvancedCommerceInAppRequestOperation::ModifySubscription
}

fn default_version() -> AdvancedCommerceInAppRequestVersion {
    AdvancedCommerceInAppRequestVersion::V2
}
