use serde::{Deserialize, Serialize};

use crate::models::role::Role;

/// A customer’s role for a single product within a group.
///
/// [RoleEntry](https://developer.apple.com/documentation/appstoreserverapi/roleentry)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
pub struct RoleEntry {
    /// The product identifier of the in-app purchase that the role applies to.
    ///
    /// [productId](https://developer.apple.com/documentation/appstoreserverapi/productid)
    #[serde(rename = "productId")]
    pub product_id: Option<String>,

    /// The customer’s role for the product.
    ///
    /// [role](https://developer.apple.com/documentation/appstoreserverapi/role)
    #[serde(rename = "role")]
    pub role: Option<Role>,
}
