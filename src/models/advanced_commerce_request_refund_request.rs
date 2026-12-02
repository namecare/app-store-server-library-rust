use serde::{Deserialize, Serialize};

use crate::models::advanced_commerce_refund_item::AdvancedCommerceRefundItem;
use crate::models::advanced_commerce_request_info::AdvancedCommerceRequestInfo;

/// The request body for requesting a refund for a transaction (version 2).
///
/// [RequestRefundRequest](https://developer.apple.com/documentation/advancedcommerceapi/requestrefundrequest)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceRequestRefundRequest {
    /// [currency](https://developer.apple.com/documentation/advancedcommerceapi/currency)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,

    /// [RefundItem](https://developer.apple.com/documentation/advancedcommerceapi/refunditem)
    pub refund_item: AdvancedCommerceRefundItem,

    /// [refundRiskingPreference](https://developer.apple.com/documentation/advancedcommerceapi/refundriskingpreference)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refund_risking_preference: Option<bool>,

    /// [requestInfo](https://developer.apple.com/documentation/advancedcommerceapi/requestinfo)
    pub request_info: AdvancedCommerceRequestInfo,

    /// [storefront](https://developer.apple.com/documentation/advancedcommerceapi/storefront)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub storefront: Option<String>,
}

impl AdvancedCommerceRequestRefundRequest {
    pub fn new(refund_item: AdvancedCommerceRefundItem, request_info: AdvancedCommerceRequestInfo) -> Self {
        Self {
            currency: None,
            refund_item,
            refund_risking_preference: None,
            request_info,
            storefront: None,
        }
    }

    pub fn with_currency(mut self, currency: String) -> Self {
        self.currency = Some(currency);
        self
    }

    pub fn with_refund_risking_preference(mut self, refund_risking_preference: bool) -> Self {
        self.refund_risking_preference = Some(refund_risking_preference);
        self
    }

    pub fn with_storefront(mut self, storefront: String) -> Self {
        self.storefront = Some(storefront);
        self
    }
}
