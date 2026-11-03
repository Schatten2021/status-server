use std::collections::HashMap;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use axum::extract::Request;
use crate::backend::state::State;
use crate::InitializationError;
use crate::{Component, Element};


/// The Core of the server.
///
/// This is the owning handle for a status-server backend.
///
/// It can also be given to a [`axum::Router`] for route handling.
///
/// # Note
/// Cloning this only clones the handle, _not_ the backend.
///
/// Dropping all [`Server`]s also drops the backend, since all components only get a
/// [`std::sync::Weak`] reference to the underlying backend. This means that all backends will also
/// be dropped.
#[derive(Clone)]
pub struct Server {
    state: Arc<State>
}
impl Server {
    /// Creates a new backend with the given config path
    #[must_use]
    pub fn new(config_path: PathBuf) -> Self {
        Self {
            state: State::create(config_path)
        }
    }
    /// Adds a component to the [`Server`].
    ///
    /// # Note
    /// Added components are immediately created & initialized, so they immediately start running.
    pub fn add_component<C: Component>(&self) -> Result<(), InitializationError<C>> {
        self.state.add_component::<C>()
    }
    /// Checks that the config for a given [`Component`] is correct/available.
    #[must_use]
    pub fn check_config<C: Component>(&self) -> Option<Result<C::Config, toml::de::Error>> {
        if !self.state.has_config::<C>() { return None }
        Some(self.state.try_get_config::<C>())
    }
    /// Triggers a reload of the configuration.
    ///
    /// This includes re-reading the config file as well as reconfiguring all [`Component`]s.
    pub fn reload_config(&self) {
        self.state.reload_config();
    }
    /// returns a map of all [`Element`]s that the backend currently has.
    #[must_use]
    pub fn elements(&self) -> HashMap<Box<str>, Arc<Element>> {
        self.state.all_elements()
    }
    /// returns a specific [`Element`] from the backend.
    #[must_use]
    pub fn get_element(&self, id: &str) -> Option<Arc<Element>> {
        self.state.get_element(id)
    }
    /// returns a reference to a [`Component`].
    #[must_use]
    pub fn component<C: Component>(&self) -> Option<crate::ComponentRef<C>> {
        self.state.get_component::<C>()
            .map(|lock| lock.read_arc())
            .map(crate::ComponentRef)
    }
    /// returns a mutable reference to a [`Component`].
    #[must_use]
    pub fn component_mut<C: Component>(&self) -> Option<crate::ComponentRefMut<C>> {
        self.state.get_component::<C>()
            .map(|lock| lock.write_arc())
            .map(crate::ComponentRefMut)
    }
    /// Returns current path to the configuration file.
    #[must_use]
    pub fn get_config_path(&self) -> PathBuf {
        self.state.get_config_path()
    }
    /// Sets the path to the configuration file.
    ///
    /// # Note
    /// This does _not_ automatically trigger a reload of the config. That still hast to be done manually.
    pub fn set_config_path(&self, path: PathBuf) {
        self.state.set_config_path(path);
    }
}
impl<A, State> axum::handler::Handler<A, State> for Server {
    type Future = Pin<Box<dyn Future<Output=axum::response::Response> + Send + 'static>>;

    fn call(self, req: Request, _state: State) -> Self::Future {
        let handle = self.state.get_handler(&req);
        Box::pin(async move {
            let Some(handler) = handle else {
                return axum::response::Response::builder()
                        .status(404)
                        .body(axum::body::Body::new(r"<h1>Unknown Endpoint</h1>".to_string()))
                        .unwrap()
            };
            handler.handle(req).await
        })
    }
}
