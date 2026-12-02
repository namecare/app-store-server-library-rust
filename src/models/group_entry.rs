use serde::{Deserialize, Serialize};

use crate::models::group_type::GroupType;
use crate::models::role_entry::RoleEntry;

/// The identifier, type, and per-product roles for a group that a customer belongs to.
///
/// [GroupEntry](https://developer.apple.com/documentation/appstoreserverapi/groupentry)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
pub struct GroupEntry {
    /// The identifier of the group.
    ///
    /// [groupId](https://developer.apple.com/documentation/appstoreserverapi/groupid)
    #[serde(rename = "groupId")]
    pub group_id: Option<String>,

    /// The type of the group.
    ///
    /// [groupType](https://developer.apple.com/documentation/appstoreserverapi/grouptype)
    #[serde(rename = "groupType")]
    pub group_type: Option<GroupType>,

    /// The customer’s roles in this group, one for each of your products that the group provides access to.
    /// Present for a group with a `group_type` of `Organization`, and absent for `Consumer`.
    ///
    /// [roles](https://developer.apple.com/documentation/appstoreserverapi/groupentry)
    #[serde(rename = "roles")]
    pub roles: Option<Vec<RoleEntry>>,
}
