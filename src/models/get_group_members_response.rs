use serde::{Deserialize, Serialize};

use crate::models::group_member_entry::GroupMemberEntry;

/// A response that contains a page of the customers that belong to a group.
///
/// [GetGroupMembersResponse](https://developer.apple.com/documentation/appstoreserverapi/getgroupmembersresponse)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
pub struct GetGroupMembersResponse {
    /// An array of the customers that belong to the group.
    ///
    /// [members](https://developer.apple.com/documentation/appstoreserverapi/getgroupmembersresponse)
    #[serde(rename = "members")]
    pub members: Option<Vec<GroupMemberEntry>>,

    /// A token you send in a subsequent request to get the next set of members.
    /// The response includes this value only when more members are available.
    ///
    /// [paginationToken](https://developer.apple.com/documentation/appstoreserverapi/paginationtoken)
    #[serde(rename = "paginationToken")]
    pub pagination_token: Option<String>,

    /// A Boolean value that indicates whether the group has more members than the response contains.
    ///
    /// [hasMore](https://developer.apple.com/documentation/appstoreserverapi/hasmore)
    #[serde(rename = "hasMore")]
    pub has_more: Option<bool>,
}
