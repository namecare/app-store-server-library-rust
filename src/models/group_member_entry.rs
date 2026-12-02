use serde::{Deserialize, Serialize};

/// A customer that belongs to a group.
///
/// [GroupMemberEntry](https://developer.apple.com/documentation/appstoreserverapi/groupmemberentry)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
pub struct GroupMemberEntry {
    /// The unique identifier of the member’s app download transaction.
    ///
    /// [appTransactionId](https://developer.apple.com/documentation/appstoreserverapi/apptransactionid)
    #[serde(rename = "appTransactionId")]
    pub app_transaction_id: Option<String>,
}
