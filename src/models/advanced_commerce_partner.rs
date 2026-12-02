use serde::{Deserialize, Serialize};

/// The partner or creator for an Advanced Commerce item.
///
/// [advancedCommercePartner](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercepartner)
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommercePartner {
    /// The identifier of the partner.
    ///
    /// [advancedCommercePartnerId](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercepartnerid)
    pub id: Option<String>,

    /// The name of the partner.
    ///
    /// [advancedCommercePartnerName](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercepartnername)
    pub name: Option<String>,
}
