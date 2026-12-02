use serde::{Deserialize, Serialize};

use crate::models::advanced_commerce_in_app_request::AdvancedCommerceInAppRequest;
use crate::models::advanced_commerce_in_app_request_operation::AdvancedCommerceInAppRequestOperation;
use crate::models::advanced_commerce_in_app_request_version::AdvancedCommerceInAppRequestVersion;
use crate::models::advanced_commerce_request_info::AdvancedCommerceRequestInfo;

/// The request your app provides to reactivate a subscription that has automatic renewal turned off (version 2).
///
/// [SubscriptionReactivateInAppRequest](https://developer.apple.com/documentation/advancedcommerceapi/subscriptionreactivateinapprequest)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceSubscriptionReactivateInAppRequest {
    /// The operation type for this request. Value: REACTIVATE_SUBSCRIPTION
    #[serde(default = "default_operation")]
    pub operation: AdvancedCommerceInAppRequestOperation,

    /// The version of this request. Value: 2
    ///
    /// [version](https://developer.apple.com/documentation/advancedcommerceapi/version)
    #[serde(default = "default_version")]
    pub version: AdvancedCommerceInAppRequestVersion,

    /// [requestInfo](https://developer.apple.com/documentation/advancedcommerceapi/requestinfo)
    pub request_info: AdvancedCommerceRequestInfo,

    /// [storefront](https://developer.apple.com/documentation/advancedcommerceapi/storefront)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub storefront: Option<String>,

    /// [transactionId](https://developer.apple.com/documentation/advancedcommerceapi/transactionid)
    pub transaction_id: String,
}

impl AdvancedCommerceSubscriptionReactivateInAppRequest {
    pub fn new(request_info: AdvancedCommerceRequestInfo, transaction_id: String) -> Self {
        Self {
            operation: default_operation(),
            version: default_version(),
            request_info,
            storefront: None,
            transaction_id,
        }
    }

    pub fn with_storefront(mut self, storefront: String) -> Self {
        self.storefront = Some(storefront);
        self
    }
}

impl AdvancedCommerceInAppRequest for AdvancedCommerceSubscriptionReactivateInAppRequest {}

fn default_operation() -> AdvancedCommerceInAppRequestOperation {
    AdvancedCommerceInAppRequestOperation::ReactivateSubscription
}

fn default_version() -> AdvancedCommerceInAppRequestVersion {
    AdvancedCommerceInAppRequestVersion::V2
}
