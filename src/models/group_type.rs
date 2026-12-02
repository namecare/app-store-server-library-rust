use serde::{Deserialize, Serialize};

/// A string that describes the kind of multiseat purchase a customer’s access comes from.
///
/// [groupType](https://developer.apple.com/documentation/appstoreserverapi/grouptype)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
pub enum GroupType {
    /// An organization bought seats through Volume Purchasing and assigned one to the customer.
    #[serde(rename = "ORGANIZATION")]
    Organization,
    /// A subscriber bought seats through Group Purchases and invited the customer to join.
    #[serde(rename = "CONSUMER")]
    Consumer,

    /// A value the App Store sent that this version of the
    /// library does not support, preserved as received.
    #[serde(untagged)]
    NotSupported(String),
}

impl GroupType {
    pub fn raw_value(&self) -> &str {
        match self {
            GroupType::Organization => "ORGANIZATION",
            GroupType::Consumer => "CONSUMER",
            GroupType::NotSupported(value) => value.as_str(),
        }
    }
}
