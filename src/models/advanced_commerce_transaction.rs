use serde::{Deserialize, Serialize};

/// A signed transaction, and its signed renewal information if it's a subscription.
///
/// [Transaction](https://developer.apple.com/documentation/advancedcommerceapi/transaction)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceTransaction {
    /// [JWSRenewalInfo](https://developer.apple.com/documentation/advancedcommerceapi/jwsrenewalinfo)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signed_renewal_info: Option<String>,

    /// [JWSTransaction](https://developer.apple.com/documentation/advancedcommerceapi/jwstransaction)
    pub signed_transaction_info: String,
}
