use serde::{Deserialize, Serialize};

/// A string that describes the store the customer obtained the app from.
///
/// [storeType](https://developer.apple.com/documentation/appstoreserverapi/storetype)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
pub enum StoreType {
    /// The customer obtained the app from the App Store.
    #[serde(rename = "CONSUMER")]
    Consumer,

    /// A value the App Store sent that this version of the
    /// library does not support, preserved as received.
    #[serde(untagged)]
    NotSupported(String),
}

impl StoreType {
    pub fn raw_value(&self) -> &str {
        match self {
            StoreType::Consumer => "CONSUMER",
            StoreType::NotSupported(value) => value.as_str(),
        }
    }
}
