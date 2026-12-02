use serde::{Deserialize, Serialize};

/// A string that describes whether the transaction was purchased by the customer, or is available to them through Family Sharing, an organization, or a group.
///
/// [inAppOwnershipType](https://developer.apple.com/documentation/appstoreserverapi/inappownershiptype)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
pub enum InAppOwnershipType {
    #[serde(rename = "FAMILY_SHARED")]
    FamilyShared,
    #[serde(rename = "PURCHASED")]
    Purchased,
    /// The transaction belongs to a customer who has access through an organization or group.
    #[serde(rename = "ASSIGNED")]
    Assigned,

    /// A value the App Store sent that this version of the
    /// library does not support, preserved as received.
    #[serde(untagged)]
    NotSupported(String),
}

impl InAppOwnershipType {
    pub fn raw_value(&self) -> &str {
        match self {
            InAppOwnershipType::FamilyShared => "FAMILY_SHARED",
            InAppOwnershipType::Purchased => "PURCHASED",
            InAppOwnershipType::Assigned => "ASSIGNED",
            InAppOwnershipType::NotSupported(value) => value.as_str(),
        }
    }
}
