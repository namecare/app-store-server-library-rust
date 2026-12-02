use serde::{Deserialize, Serialize};

/// The mini app partner for an Advanced Commerce item.
///
/// Used both in Advanced Commerce API requests and in decoded transaction and renewal data.
/// Include partners in a request only if your app participates in the Mini Apps Partner Program.
///
/// [Partner](https://developer.apple.com/documentation/advancedcommerceapi/partner)
/// [advancedCommercePartner](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercepartner)
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedCommercePartner {
    /// The unique identifier you set for the mini app partner. Required in requests.
    ///
    /// [advancedCommercePartnerId](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercepartnerid)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    /// The name of the mini app partner. Required in requests.
    ///
    /// [advancedCommercePartnerName](https://developer.apple.com/documentation/appstoreserverapi/advancedcommercepartnername)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl AdvancedCommercePartner {
    pub fn new(id: String, name: String) -> Self {
        Self {
            id: Some(id),
            name: Some(name),
        }
    }
}
