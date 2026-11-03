use axum::extract::Request;
use axum::response::Response;

/// A handler for an HTTP request.
#[async_trait::async_trait]
pub trait RequestHandler: 'static + Send + Sync {
    /// Checks whether the [`RequestHandler`] should handle the given request (i.e. by checking the
    /// path)
    fn handles(&self, request: &Request) -> bool;

    /// Actually handles the request.
    ///
    /// # Note
    /// The caller should always check whether the request can be handled by calling
    /// [`Self::handles`] first. Not doing so is considered a logic bug and _may_ panic.
    async fn handle(&self, request: Request) -> Response;
}