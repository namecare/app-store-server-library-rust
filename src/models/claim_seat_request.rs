use serde::{Deserialize, Serialize};

/// The request body that contains the information to claim a seat in a group subscription that uses developer-hosted invitations.
///
/// [ClaimSeatRequest](https://developer.apple.com/documentation/appstoreserverapi/claimseatrequest)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ClaimSeatRequest {
    /// A unique identifier you generate for the claim, which makes the request safe to repeat.
    /// Reuse the same value when you retry a failed or timed-out claim.
    ///
    /// [requestIdentifier](https://developer.apple.com/documentation/appstoreserverapi/requestidentifier)
    pub request_identifier: String,

    /// The app transaction identifier of the customer who occupies the seat. Include this value if you know it when you claim the seat.
    ///
    /// [appTransactionId](https://developer.apple.com/documentation/appstoreserverapi/apptransactionid)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_transaction_id: Option<String>,
}

impl ClaimSeatRequest {
    /// Creates a new `ClaimSeatRequest` with the specified request identifier.
    pub fn new(request_identifier: impl Into<String>) -> Self {
        Self {
            request_identifier: request_identifier.into(),
            app_transaction_id: None,
        }
    }

    /// Sets the app transaction identifier of the customer who occupies the seat.
    pub fn with_app_transaction_id(mut self, app_transaction_id: impl Into<String>) -> Self {
        self.app_transaction_id = Some(app_transaction_id.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialization_omits_missing_app_transaction_id() {
        let request = ClaimSeatRequest::new("a1b2c3");
        let json = serde_json::to_string(&request).unwrap();
        assert_eq!(json, r#"{"requestIdentifier":"a1b2c3"}"#);
    }

    #[test]
    fn test_serialization_with_app_transaction_id() {
        let request = ClaimSeatRequest::new("a1b2c3").with_app_transaction_id("700000000000000000");
        let json = serde_json::to_string(&request).unwrap();
        assert_eq!(
            json,
            r#"{"requestIdentifier":"a1b2c3","appTransactionId":"700000000000000000"}"#
        );
    }
}
