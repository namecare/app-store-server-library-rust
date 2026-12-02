use serde::{Deserialize, Serialize};

use crate::models::advanced_commerce_in_app_request::AdvancedCommerceInAppRequest;
use crate::models::advanced_commerce_in_app_request_operation::AdvancedCommerceInAppRequestOperation;
use crate::models::advanced_commerce_in_app_request_version::AdvancedCommerceInAppRequestVersion;
use crate::models::advanced_commerce_one_time_charge_item::AdvancedCommerceOneTimeChargeItem;
use crate::models::advanced_commerce_request_info::AdvancedCommerceRequestInfo;
use crate::models::helper_validation_utils::{validate_items, ValidationError};

/// The request data your app provides when a customer purchases a one-time-charge product (version 2).
///
/// [OneTimeChargeCreateRequest](https://developer.apple.com/documentation/advancedcommerceapi/onetimechargecreaterequest)
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceOneTimeChargeCreateRequest {
    /// The constant that represents the operation of this request.
    /// Value: CREATE_ONE_TIME_CHARGE
    #[serde(default = "default_operation")]
    pub operation: AdvancedCommerceInAppRequestOperation,

    /// The version number of the API. Value: 2
    ///
    /// [version](https://developer.apple.com/documentation/advancedcommerceapi/version)
    #[serde(default = "default_version")]
    pub version: AdvancedCommerceInAppRequestVersion,

    /// The metadata of the request.
    ///
    /// [requestInfo](https://developer.apple.com/documentation/advancedcommerceapi/requestinfo)
    pub request_info: AdvancedCommerceRequestInfo,

    /// The currency of the price of the product.
    ///
    /// [currency](https://developer.apple.com/documentation/advancedcommerceapi/currency)
    pub currency: String,

    /// The one-time charge products for purchase.
    ///
    /// [OneTimeChargeItem](https://developer.apple.com/documentation/advancedcommerceapi/onetimechargeitem)
    pub items: Vec<AdvancedCommerceOneTimeChargeItem>,

    /// The storefront for the transaction.
    ///
    /// [storefront](https://developer.apple.com/documentation/advancedcommerceapi/storefront)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub storefront: Option<String>,

    /// The tax code for this product.
    ///
    /// [taxCode](https://developer.apple.com/documentation/advancedcommerceapi/taxcode)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_code: Option<String>,
}

impl AdvancedCommerceOneTimeChargeCreateRequest {
    pub fn new(
        request_info: AdvancedCommerceRequestInfo,
        currency: String,
        items: Vec<AdvancedCommerceOneTimeChargeItem>,
    ) -> Result<Self, ValidationError> {
        Ok(Self {
            operation: default_operation(),
            version: default_version(),
            request_info,
            currency,
            items: validate_items(items)?,
            storefront: None,
            tax_code: None,
        })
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

impl AdvancedCommerceInAppRequest for AdvancedCommerceOneTimeChargeCreateRequest {}

fn default_operation() -> AdvancedCommerceInAppRequestOperation {
    AdvancedCommerceInAppRequestOperation::CreateOneTimeCharge
}

fn default_version() -> AdvancedCommerceInAppRequestVersion {
    AdvancedCommerceInAppRequestVersion::V2
}
