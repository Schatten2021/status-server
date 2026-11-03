use std::collections::HashMap;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use axum::extract::Request;
use crate::backend::state::State;
use crate::InitializationError;
use crate::{Component, Element};

#[derive(Clone)]
pub struct Server {
    state: Arc<State>
}
impl Server {
    pub fn new(config_path: PathBuf) -> Self {
        Self {
            state: State::create(config_path)
        }
    }
    pub fn add_component<C: Component>(&self) -> Result<(), InitializationError<C>> {
        self.state.add_component::<C>()
    }
    pub fn check_config<C: Component>(&self) -> Option<Result<C::Config, toml::de::Error>> {
        if !self.state.has_config::<C>() { return None }
        Some(self.state.try_get_config::<C>())
    }
    pub fn reload_config(&self) {
        self.state.reload_config();
    }
    pub fn elements(&self) -> HashMap<Box<str>, Arc<Element>> {
        self.state.all_elements()
    }
    pub fn get_element(&self, id: &str) -> Option<Arc<Element>> {
        self.state.get_element(id)
    }
    pub fn component<C: Component>(&self) -> Option<parking_lot::ArcRwLockReadGuard<parking_lot::RawRwLock, C>> {
        self.state.get_component::<C>().map(|lock| lock.read_arc())
    }
    pub fn component_mut<C: Component>(&self) -> Option<parking_lot::ArcRwLockWriteGuard<parking_lot::RawRwLock, C>> {
        self.state.get_component::<C>().map(|lock| lock.write_arc())
    }
    pub fn get_config_path(&self) -> PathBuf {
        self.state.get_config_path()
    }
    pub fn set_config_path(&self, path: PathBuf) {
        self.state.set_config_path(path)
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
                        .body(axum::body::Body::new(r#"<h1>Unknown Endpoint</h1>"#.to_string()))
                        .unwrap()
            };
            handler.handle(req).await
        })
    }
}
