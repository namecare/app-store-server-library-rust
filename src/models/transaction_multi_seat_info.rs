use serde::{Deserialize, Serialize};

use crate::models::invitation_management::InvitationManagement;
use crate::models::multi_seat_price_tier::MultiSeatPriceTier;

/// Information about the seats in a transaction for a subscription that a customer buys as a multiseat purchase.
///
/// [TransactionMultiSeatInfo](https://developer.apple.com/documentation/appstoreserverapi/transactionmultiseatinfo)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TransactionMultiSeatInfo {
    /// A value that indicates whether Apple or your app hosts the invitations to the seats of the purchase.
    ///
    /// [invitationManagement](https://developer.apple.com/documentation/appstoreserverapi/invitationmanagement)
    pub invitation_management: Option<InvitationManagement>,

    /// An array of price tiers, each containing a price per seat and the number of seats in this transaction at that price.
    ///
    /// [MultiSeatPriceTier](https://developer.apple.com/documentation/appstoreserverapi/multiseatpricetier)
    pub price_tiers: Option<Vec<MultiSeatPriceTier>>,

    /// The number of seats in this transaction that a seat-based refund revoked.
    ///
    /// [revokedSeatQuantity](https://developer.apple.com/documentation/appstoreserverapi/revokedseatquantity)
    pub revoked_seat_quantity: Option<i32>,
}
