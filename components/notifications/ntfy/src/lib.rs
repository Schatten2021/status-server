//! Component for sending Push-Notification via [NTFY](https://ntfy.sh)

#![cfg_attr(not(debug_assertions), deny(missing_docs))]
#![cfg_attr(debug_assertions, warn(missing_docs))]
#![warn(clippy::pedantic)]
#![warn(clippy::complexity, clippy::suspicious, clippy::perf, clippy::style, clippy::allow_attributes_without_reason)]
#![allow(
    clippy::needless_continue,
    reason = "adding a `continue` often makes the code easier to read."
)]
#![allow(
    clippy::missing_errors_doc,
    clippy::doc_markdown,
    reason = "don't want these lints."
)]
#![cfg_attr(not(debug_assertions), deny(clippy::undocumented_unsafe_blocks))]
#![cfg_attr(debug_assertions, warn(clippy::undocumented_unsafe_blocks))]

#[allow(unused_imports, reason="is usually used when anything other than `filters` are selected.")]
#[macro_use]
extern crate tracing;

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use base::{Change, Handle, InitHandle, Notification};
use utilities::filter::Filter;
use utilities::{ElementExt, Status};

fn default_message() -> String {
    "{element} {reason_long}".to_string()
}

// TODO: support actions?
#[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq)]
/// The configuration for the [`NtfyNotifications`] component.
pub struct Config {
    /// The base URL of the NTFY server.
    pub base: String,
    /// The topic which to send the notifications to
    pub topic: String,
    /// The title of the notification.
    pub title: Option<String>,
    #[serde(default="default_message")]
    /// The message to send
    pub message: String,
    /// see the [NTFY docs](https://docs.ntfy.sh/publish)
    #[serde(default)]
    pub tags: Vec<String>,
    /// see the [NTFY docs](https://docs.ntfy.sh/publish)
    pub priority: Option<u8>,
    /// see the [NTFY docs](https://docs.ntfy.sh/publish)
    pub click: Option<url::Url>,
    /// see the [NTFY docs](https://docs.ntfy.sh/publish)
    pub attach: Option<url::Url>,
    /// see the [NTFY docs](https://docs.ntfy.sh/publish)
    pub markdown: Option<bool>,
    /// see the [NTFY docs](https://docs.ntfy.sh/publish)
    pub icon: Option<url::Url>,
    /// see the [NTFY docs](https://docs.ntfy.sh/publish)
    pub filename: Option<String>,
    /// see the [NTFY docs](https://docs.ntfy.sh/publish)
    pub delay: Option<String>,
    /// see the [NTFY docs](https://docs.ntfy.sh/publish)
    pub email: Option<String>,
    /// see the [NTFY docs](https://docs.ntfy.sh/publish)
    pub call: Option<String>,
    #[serde(default)]
    /// Additional filtering to apply
    pub filter: Filter,
    /// The authentication token to use to authenticate as a user.
    pub auth_token: Option<String>,
}

#[derive(serde::Serialize, Clone, Debug)]
struct NotificationBody {
    topic: String,
    #[serde(skip_serializing_if="Option::is_none")]
    message: Option<String>,
    #[serde(skip_serializing_if="Option::is_none")]
    title: Option<String>,
    #[serde(skip_serializing_if="Vec::is_empty")]
    tags: Vec<String>,
    #[serde(skip_serializing_if="Option::is_none")]
    priority: Option<u8>,
    #[serde(skip_serializing_if="Option::is_none")]
    click: Option<url::Url>,
    #[serde(skip_serializing_if="Option::is_none")]
    attach: Option<url::Url>,
    #[serde(skip_serializing_if="Option::is_none")]
    markdown: Option<bool>,
    #[serde(skip_serializing_if="Option::is_none")]
    icon: Option<url::Url>,
    #[serde(skip_serializing_if="Option::is_none")]
    filename: Option<String>,
    #[serde(skip_serializing_if="Option::is_none")]
    delay: Option<String>,
    #[serde(skip_serializing_if="Option::is_none")]
    email: Option<String>,
    #[serde(skip_serializing_if="Option::is_none")]
    call: Option<String>,
}
impl From<&Config> for NotificationBody {
    fn from(value: &Config) -> Self {
        Self {
            topic: value.topic.clone(),
            message: None,
            title: value.title.clone(),
            tags: value.tags.clone(),
            priority: value.priority,
            click: value.click.clone(),
            attach: value.attach.clone(),
            markdown: value.markdown,
            icon: value.icon.clone(),
            filename: value.filename.clone(),
            delay: value.delay.clone(),
            email: value.email.clone(),
            call: value.call.clone(),
        }
    }
}
/// Component for sending Push-Notification via [NTFY](https://ntfy.sh)
pub struct NtfyNotifications {
    config: Arc<RwLock<Box<[Config]>>>,
}
struct NotificationProvider {
    config: Arc<RwLock<Box<[Config]>>>,
}
impl base::Component for NtfyNotifications {
    const ID: &'static str = "ntfy";
    type Config = utilities::config::Notification<Vec<Config>>;
    type ConfigError = !;

    fn new(config: Self::Config, _handle: Handle) -> Result<Self, Self::ConfigError> {
        Ok(Self {
            config: Arc::new(RwLock::new(config.notification.into_boxed_slice()))
        })
    }

    type InitializationError = !;

    fn init(&mut self, init_handle: InitHandle, _handle: Handle) -> Result<(), Self::InitializationError> {
        init_handle.add_notification_provider(NotificationProvider {
            config: self.config.clone(),
        });
        Ok(())
    }

    fn reconfigure(&mut self, config: Self::Config) -> Result<(), Self::ConfigError> {
        *self.config.write() = config.notification.into_boxed_slice();
        Ok(())
    }
}
impl base::NotificationProvider for NotificationProvider {
    fn notify(&self, notification: Notification) {
        let element = notification.element.name()
            .unwrap_or_else(|| Box::from(&*notification.element_id))
            .to_string();
        let mut format_values = HashMap::from([
            ("element_id".to_string(), notification.element_id.clone().to_string()),
            ("element".to_string(), element.clone())
        ]);
        if &*notification.attribute_id == utilities::ONLINE_ATTRIBUTE_ID {
            match &notification.change {
                Change::Change(_, val) |
                Change::New(val) => {
                    let ident = match Status::try_from(&**val) {
                        Ok(Status::Online) => "went online",
                        Ok(Status::Degraded) => "went offline",
                        Ok(Status::Offline) => "degraded in performance",
                        Err(utilities::status::NotAStatus) => {
                            error!("online status for {element} is not invalid!");
                            return;
                        }
                        Ok(other) => {
                            debug!("unhandled online status: {other}");
                            return;
                        }
                    };
                    format_values.insert("reason_short".to_string(), ident.to_string());
                    format_values.insert("reason_long".to_string(), ident.to_string());
                }
                Change::Delete(_) => {
                    format_values.insert("reason_short".to_string(), "got their status deleted".to_string());
                    format_values.insert("reason_long".to_string(), "got their online-status attribute removed".to_string());
                }
            }
        } else {
            let (short, long) = match &notification.change {
                Change::New(new) => (
                    format!("got attribute {}", notification.attribute_id),
                    format!("attribute {} got created ({new})", notification.attribute_id),
                ),
                Change::Change(old, new) => (
                    format!("attribute {} changed", notification.attribute_id),
                    format!("attribute {} changed ({old} => {new})", notification.attribute_id),
                ),
                Change::Delete(old) => (
                    format!("attribute {} got deleted", notification.attribute_id),
                    format!("attribute {} got deleted ({old})", notification.attribute_id),
                ),
            };
            format_values.insert("reason_short".to_string(), short);
            format_values.insert("reason_long".to_string(), long);
        }
        debug!("sending ntfy notification with format values: {:?}", format_values);
        let client = reqwest::Client::new();
        let lock = self.config.read();
        for config in &*lock {
            use strfmt::Format;
            if !config.filter.allows(&notification) {
                trace!("message filtered out through config");
                continue;
            }
            debug!("sending ntfy notification to {}", config.base);
            let title = config.title.as_ref().map(|t| {
                t.format(&format_values).unwrap_or_else(|e| {
                    error!("couldn't format message: {e}");
                    t.clone()
                })
            });
            let message = config.message.format(&format_values).unwrap_or_else(|_| config.message.clone());

            let mut body = NotificationBody::from(config);
            body.message = Some(message.clone());
            body.title = title;
            trace!("finished ntfy notification: {:?}", body);
            let mut request = client.post(&config.base)
                .json(&body);
            if let Some(token) = &config.auth_token {
                request = request.bearer_auth(token);
            }
            tokio::spawn(request.send());
        }
    }
}


#[cfg(test)]
mod test {
    use base::Component;
    use utilities::filter::{FilterPriority, SingleFilter};
    use utilities::parse_test;
    use toml::toml;
    use super::*;

    parse_test!(empty(<NtfyNotifications as Component>::Config): toml::Table::new() => error);
    parse_test!(full(<NtfyNotifications as Component>::Config): toml!{
        [[notify]]
        base = "ntfy.sh"
        topic = "test"
        title = "{element_id} {reason_short}"
        message = "{element_id} {reason_long}"
        tags = ["foo"]
        priority = 1
        click = "https://example.com"
        attach = "https://example.com/file.jpg"
        markdown = true
        icon = "https://example.com/icon.png"
        filename = "file.jpg"
        delay = "30min"
        email = "foo@example.com"
        call = "+1234556789"

        filter.changes.default = "deny"
        auth_token = "tk_asdf"
    } => utilities::config::Notification::new(vec![
        Config {
            base: "ntfy.sh".to_string(),
            topic: "test".to_string(),
            title: Some("{element_id} {reason_short}".to_string()),
            message: "{element_id} {reason_long}".to_string(),
            tags: vec!["foo".to_string()],
            priority: Some(1),
            click: Some("https://example.com".parse().unwrap()),
            attach: Some("https://example.com/file.jpg".parse().unwrap()),
            markdown: Some(true),
            icon: Some("https://example.com/icon.png".parse().unwrap()),
            filename: Some("file.jpg".to_string()),
            delay: Some("30min".to_string()),
            email: Some("foo@example.com".to_string()),
            call: Some("+1234556789".to_string()),
            filter: Filter {
                component: SingleFilter::default(),
                entity: SingleFilter::default(),
                state_changes: SingleFilter {
                    whitelist: vec![],
                    blacklist: vec![],
                    priority: FilterPriority::Blacklist,
                },
            },
            auth_token: Some("tk_asdf".to_string()),
        },
    ]));
    // TODO: add formatting test
}
