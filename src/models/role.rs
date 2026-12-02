use serde::{Deserialize, Serialize};

/// A string that identifies a customer’s role for a product within a group.
///
/// [role](https://developer.apple.com/documentation/appstoreserverapi/role)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
pub enum Role {
    /// The customer has a seat in the group but doesn’t administer it.
    #[serde(rename = "NONE")]
    None,
    /// The customer administers the group for the product.
    #[serde(rename = "ADMIN")]
    Admin,

    /// A value the App Store sent that this version of the
    /// library does not support, preserved as received.
    #[serde(untagged)]
    NotSupported(String),
}

impl Role {
    pub fn raw_value(&self) -> &str {
        match self {
            Role::None => "NONE",
            Role::Admin => "ADMIN",
            Role::NotSupported(value) => value.as_str(),
        }
    }
}
