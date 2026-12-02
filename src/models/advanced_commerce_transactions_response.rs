use serde::{Deserialize, Serialize};

use crate::models::advanced_commerce_transaction::AdvancedCommerceTransaction;

/// The response of the version 2 Advanced Commerce server endpoints.
///
/// [TransactionsResponse](https://developer.apple.com/documentation/advancedcommerceapi/transactionsresponse)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommerceTransactionsResponse {
    /// [JWSRenewalInfo](https://developer.apple.com/documentation/advancedcommerceapi/jwsrenewalinfo)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signed_renewal_info: Option<String>,

    /// [JWSTransaction](https://developer.apple.com/documentation/advancedcommerceapi/jwstransaction)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signed_transaction_info: Option<String>,

    /// [Transaction](https://developer.apple.com/documentation/advancedcommerceapi/transaction)
    pub transactions: Vec<AdvancedCommerceTransaction>,
}
