use serde::{Deserialize, Serialize};

/// The reason that more than one transaction represents a subscription period.
///
/// [additionalTransactionReason](https://developer.apple.com/documentation/appstoreserverapi/additionaltransactionreason)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
pub enum AdditionalTransactionReason {
    /// The group purchaser added seats to the subscription during the period.
    #[serde(rename = "SEAT_ADDITION")]
    SeatAddition,

    /// A value the App Store sent that this version of the
    /// library does not support, preserved as received.
    #[serde(untagged)]
    NotSupported(String),
}

impl AdditionalTransactionReason {
    pub fn raw_value(&self) -> &str {
        match self {
            AdditionalTransactionReason::SeatAddition => "SEAT_ADDITION",
            AdditionalTransactionReason::NotSupported(value) => value.as_str(),
        }
    }
}
