//! Types for interacting with the authentication API.

use crate::ApiType;
use crate::api_type;

api_type!(
    /// attempts to log into the server
    struct LoginRequest {
        /// The username of the user
        username: String,
        /// The password of the user
        password: String,
    }
);
api_type!(
    /// Response received upon successful login
    struct LoginResponse {
        /// The ID of the session used for further authentication.
        session_id: String,
    }
);
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
#[expect(private_bounds, reason="this is supposed to be private to prevent accidentally sending\
    the wrong type that might not be understood by the server.")]
/// Generic wrapper around for requests that are authenticated.
pub struct AuthenticatedRequest<T: ApiType> {
    /// The session ID as received from a [`LoginResponse`].
    pub session_id: String,

    /// The actual content of the request.
    pub content: T,
}
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
/// For requests that merely need to assert that the connected client is authenticated.
pub struct Authentication {
    /// The session ID as received from a [`LoginResponse`].
    pub session_id: String,
}