use serde::{Deserialize, Serialize};

/// The type of revocation for a transaction.
///
/// [revocationType](https://developer.apple.com/documentation/appstoreserverapi/revocationtype)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
pub enum RevocationType {
    /// The transaction has a full refund.
    #[serde(rename = "REFUND_FULL")]
    RefundFull,
    /// The transaction has a prorated refund.
    #[serde(rename = "REFUND_PRORATED")]
    RefundProrated,
    /// The transaction is revoked from Family Sharing.
    #[serde(rename = "FAMILY_REVOKE")]
    FamilyRevoke,
    /// The organization or group purchaser removed the transaction from the customer,
    /// the customer left the group, or a refund removed their seat.
    #[serde(rename = "ASSIGNMENT_REVOKE")]
    AssignmentRevoke,

    /// A value the App Store sent that this version of the
    /// library does not support, preserved as received.
    #[serde(untagged)]
    NotSupported(String),
}
