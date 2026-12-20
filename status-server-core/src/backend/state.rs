use std::any::TypeId;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use parking_lot::RwLock;
use untyped::TypeMap;
use crate::config::Config;
use super::component_wrapper as wrapper;
use crate::errors::InitializationError;

pub(crate) struct State {
    elements: RwLock<HashMap<Box<str>, Arc<crate::Element>>>,
    components: RwLock<TypeMap<RwLock<wrapper::ComponentInfo>, (), wrapper::UntypedComponent>>,
    notification_provider: RwLock<Vec<(Arc<dyn crate::NotificationProvider>, TypeId)>>,
    request_handles: RwLock<Vec<(Arc<dyn crate::RequestHandler>, TypeId)>>,

    config_path: RwLock<PathBuf>,
    config: RwLock<Config>,

    tokio_handle: tokio::runtime::Handle,
}
impl State {
    pub fn read_config(path: &Path) -> Config {
        let config_str = match std::fs::read_to_string(path) {
            Ok(v) => v,
            Err(e) => {
                error!("couldn't read config file `{}`: {e}", path.to_string_lossy());
                return Config::default();
            }
        };
        match toml::from_str(&config_str) {
            Ok(v) => {
                debug!("read config: {v:?}");
                v
            },
            Err(e) => {
                error!("invalid config file: `{}`: {e}", path.to_string_lossy());
                Config::default()
            }
        }
    }
    pub fn get_config_path(&self) -> PathBuf {
        self.config_path.read().clone()
    }
    pub fn set_config_path(&self, path: PathBuf) {
        *self.config_path.write() = path;
    }
    pub fn create(config_path: PathBuf) -> Arc<Self> {
        let config = Self::read_config(&config_path);

        let this = Self {
            elements: RwLock::new(HashMap::new()),
            components: RwLock::new(TypeMap::new()),
            notification_provider: RwLock::new(Vec::new()),
            request_handles: RwLock::new(Vec::new()),

            config_path: RwLock::new(config_path),
            config: RwLock::new(config),

            tokio_handle: tokio::runtime::Handle::current(),
        };
        Arc::new(this)
    }
    pub fn try_get_config<C: crate::Component>(&self) -> Result<C::Config, toml::de::Error> {
        use serde::Deserialize;
        let lock = self.config.read();
        let Some(config) = lock.configs.get(C::ID) else {
            debug!("no config found for component {}", C::ID);
            return Ok(C::Config::default());
        };
        C::Config::deserialize(config.clone())
    }
    pub fn get_config<C: crate::Component>(&self) -> C::Config {
        self.try_get_config::<C>().unwrap_or_else(|e| {
            error!("error deserializing config: {e}");
            C::Config::default()
        })
    }
    pub fn has_config<C: crate::Component>(&self) -> bool {
        self.config.read().configs.contains_key(C::ID)
    }
    pub fn add_component<C: crate::Component>(self: &Arc<Self>) -> Result<(), InitializationError<C>> {
        if self.config.read().global.ignored.components.contains(C::ID) {
            return Err(InitializationError::Ignored);
        }
        let mut lock = self.components.write();
        if lock.contains_key::<wrapper::Inner<C>>() { return Ok(()); }

        let config = self.get_config::<C>();
        let _guard = self.tokio_handle.enter();
        let component = C::new(config, crate::Handle::new(self))
            .map_err(InitializationError::ConfigError)?;
        // NOTE: Type-Info here to ensure that the type is consistent.
        let component: wrapper::Inner<C> = Arc::new(RwLock::new(component));

        let info = RwLock::new(wrapper::ComponentInfo::new::<C>());
        lock.insert(component.clone(), info);
        drop(lock);
        component.write().init(crate::InitHandle::new::<C>(self), crate::Handle::new(self))
            .map_err(InitializationError::InitError)
    }
    pub fn get_component<C: crate::Component>(&self) -> Option<Arc<RwLock<C>>> {
        self.components.read().get::<wrapper::Inner<C>>().cloned()
    }
    pub fn register_dependency<D: crate::Component>(self: &Arc<Self>, by: TypeId) -> Result<(), InitializationError<D>> {
        self.add_component::<D>()?;
        let lock = self.components.read();
        let Some(component) = lock.additional_data::<wrapper::Inner<D>>() else {
            unreachable!("component was just added.")
        };
        component.write().required_by.insert(by);
        Ok(())
    }
    pub fn register_notification_provider<P>(&self, provider: P, component: TypeId)
    where P: crate::NotificationProvider {
        self.notification_provider.write().push((Arc::new(provider), component));
    }
    pub fn register_request_handler<H>(&self, handler: H, component: TypeId)
    where H: crate::RequestHandler {
        self.request_handles.write().push((Arc::new(handler), component));
    }
    pub fn reload_config(&self) {
        info!("reloading config");
        *self.config.write() = Self::read_config(&self.config_path.read());
        self.remove_ignored_components();
        let config_lock = self.config.read();
        let _guard = self.tokio_handle.enter();
        for (component, data) in self.components.read().entries() {
            component.reconfigure(config_lock.configs.get(data.read().id).cloned());
        }
    }
}
impl State {
    fn remove_ignored_components(&self) {
        let ids_to_remove = self.config.read().global.ignored.components.clone();
        let mut lock = self.components.write();
        let mut to_remove = lock.iter_additional_data()
            .filter_map(|info| {
                let info = info.read();
                ids_to_remove.contains(info.id).then_some(info.type_id)
            })
            .collect::<HashSet<_>>();
        let mut removed = HashSet::new();
        while !to_remove.is_empty() {
            let current_run = to_remove;
            to_remove = HashSet::new();
            for type_id in current_run {
                let Some((_component, info)) = lock.remove_by_type_id(&type_id) else { continue; };
                let info = info.into_inner();
                info!("removed component {}", info.id);
                to_remove.extend(info.required_by);
                removed.insert(type_id);
            }
        }
        drop(lock);
        self.request_handles.write().retain(|(_handle, component)| !removed.contains(component));
        self.notification_provider.write().retain(|(_, id)| !removed.contains(id));
    }
}
impl State {
    #[expect(clippy::needless_pass_by_value, reason="Not passing by reference makes the code \
    cleaner and is semantically more accurate.")]
    pub fn send_notification(&self, notification: crate::Notification) {
        let _guard = self.tokio_handle.enter();
        for (provider, _) in &*self.notification_provider.read() {
            let provider = provider.clone();
            let notification = notification.clone();
            tokio::spawn(async move {
                provider.notify(notification);
            });
        }
    }
    pub fn get_handler(&self, request: &axum::extract::Request) -> Option<Arc<dyn crate::RequestHandler>> {
        self.request_handles.read().iter()
            .map(|(h, _)| h)
            .find(|handler| handler.handles(request))
            .cloned()
    }
    pub fn get_element(&self, element_id: &str) -> Option<Arc<crate::Element>> {
        self.elements.read().get(element_id)
            .cloned()
    }
    pub fn add_element(&self, element_id: &str) -> Arc<crate::Element> {
        let mut lock = self.elements.write();
        if let Some(elem) = lock.get(element_id) { return elem.clone(); }
        let element = crate::Element::create();
        lock.insert(element_id.into(), element.clone());
        element
    }
    pub fn all_elements(&self) -> HashMap<Box<str>, Arc<crate::Element>> {
        self.elements.read().clone()
    }
    pub fn set_attribute(&self, element_id: &str, attribute_id: &str, value: crate::AttributeValue) -> Option<Arc<crate::AttributeValue>> {
        let element = self.add_element(element_id);
        let attribute = element
            .get_or_insert(attribute_id);
        let value = Arc::new(value);
        let old = attribute.set_value(value.clone());
        if matches!(&old, Some(val) if val == &value) { return old; }
        let notification = crate::Notification {
            element,
            element_id: Arc::from(element_id),
            attribute_id: Arc::from(attribute_id),
            change: match old.clone() {
                Some(old) => crate::Change::Change(old, value),
                None => crate::Change::New(value),
            },
        };
        self.send_notification(notification);
        old
    }
    pub fn delete_attribute(&self, element_id: &str, attribute_id: &str, recursive: bool) -> Option<Arc<crate::AttributeValue>> {
        let element = self.get_element(element_id)?;
        let attribute = element
            .get(attribute_id)?;
        let old_val = attribute.delete(recursive);
        if let Some(val) = old_val.clone() {
            self.send_notification(crate::Notification {
                element,
                element_id: Arc::from(element_id),
                attribute_id: Arc::from(attribute_id),
                change: crate::Change::Delete(val),
            });
        }
        old_val
    }
}