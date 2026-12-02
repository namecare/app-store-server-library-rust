use serde::{Deserialize, Serialize};

/// A value that indicates whether Apple or your app hosts the invitations to the seats of a multiseat purchase.
///
/// [invitationManagement](https://developer.apple.com/documentation/appstoreserverapi/invitationmanagement)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
pub enum InvitationManagement {
    /// The subscription uses invitations that Apple hosts.
    #[serde(rename = "APPLE")]
    Apple,
    /// The subscription uses invitations that your app hosts.
    #[serde(rename = "DEVELOPER")]
    Developer,

    /// A value the App Store sent that this version of the
    /// library does not support, preserved as received.
    #[serde(untagged)]
    NotSupported(String),
}

impl InvitationManagement {
    pub fn raw_value(&self) -> &str {
        match self {
            InvitationManagement::Apple => "APPLE",
            InvitationManagement::Developer => "DEVELOPER",
            InvitationManagement::NotSupported(value) => value.as_str(),
        }
    }
}
