use serde::{Deserialize, Serialize};

use crate::models::advanced_commerce_refund_reason::AdvancedCommerceRefundReason;
use crate::models::advanced_commerce_refund_type::AdvancedCommerceRefundType;

/// The item to refund in a version 2 refund request.
///
/// For a multiseat purchase, a request that revokes the subscription needs a refund type of
/// `FULL` or `PRORATED`; `CUSTOM` with `revoke` fails with
/// `CustomRefundWithRevokeNotAllowedForMultiSeatSubscriptionError`.
///
/// [RefundItem](https://developer.apple.com/documentation/advancedcommerceapi/refunditem)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceRefundItem {
    /// [SKU](https://developer.apple.com/documentation/advancedcommerceapi/sku)
    #[serde(rename = "SKU")]
    pub sku: String,

    /// The refund amount, in milliunits. Provide it only with the `CUSTOM` refund type.
    ///
    /// [refundAmount](https://developer.apple.com/documentation/advancedcommerceapi/refundamount)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refund_amount: Option<i64>,

    /// [refundReason](https://developer.apple.com/documentation/advancedcommerceapi/refundreason)
    pub refund_reason: AdvancedCommerceRefundReason,

    /// Possible values: FULL, PRORATED, CUSTOM
    pub refund_type: AdvancedCommerceRefundType,

    /// Whether to revoke the item.
    pub revoke: bool,
}

impl AdvancedCommerceRefundItem {
    pub fn new(
        sku: String,
        refund_reason: AdvancedCommerceRefundReason,
        refund_type: AdvancedCommerceRefundType,
        revoke: bool,
    ) -> Self {
        Self {
            sku,
            refund_amount: None,
            refund_reason,
            refund_type,
            revoke,
        }
    }

    pub fn with_refund_amount(mut self, refund_amount: i64) -> Self {
        self.refund_amount = Some(refund_amount);
        self
    }
}
