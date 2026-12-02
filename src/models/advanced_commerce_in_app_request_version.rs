use serde::{Deserialize, Serialize};

/// The version of an Advanced Commerce in-app request.
///
/// [version](https://developer.apple.com/documentation/advancedcommerceapi/version)
/// [versionV1](https://developer.apple.com/documentation/advancedcommerceapi/versionv1)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
pub enum AdvancedCommerceInAppRequestVersion {
    #[serde(rename = "1")]
    V1,
    #[serde(rename = "2")]
    V2,
}
