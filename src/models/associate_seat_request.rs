use serde::{Deserialize, Serialize};

/// The request body that contains the app transaction identifier of the customer who occupies a claimed seat.
///
/// [AssociateSeatRequest](https://developer.apple.com/documentation/appstoreserverapi/associateseatrequest)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AssociateSeatRequest {
    /// The app transaction identifier of the customer who occupies the seat.
    ///
    /// [appTransactionId](https://developer.apple.com/documentation/appstoreserverapi/apptransactionid)
    pub app_transaction_id: String,
}

impl AssociateSeatRequest {
    /// Creates a new `AssociateSeatRequest` with the specified app transaction identifier.
    pub fn new(app_transaction_id: impl Into<String>) -> Self {
        Self {
            app_transaction_id: app_transaction_id.into(),
        }
    }
}
