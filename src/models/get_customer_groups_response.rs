use serde::{Deserialize, Serialize};

use crate::models::group_entry::GroupEntry;

/// A response that contains the groups a customer belongs to, and their role in each group.
///
/// [GetCustomerGroupsResponse](https://developer.apple.com/documentation/appstoreserverapi/getcustomergroupsresponse)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
pub struct GetCustomerGroupsResponse {
    /// An array of groups that the customer belongs to. The array is empty if the customer doesn’t belong to any group.
    ///
    /// [groups](https://developer.apple.com/documentation/appstoreserverapi/getcustomergroupsresponse)
    #[serde(rename = "groups")]
    pub groups: Option<Vec<GroupEntry>>,
}
