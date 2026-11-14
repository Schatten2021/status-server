//! Component for sending E-Mail notifications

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

use std::sync::Arc;
use parking_lot::RwLock;
use base::{Change, Handle, InitHandle, Notification};
use utilities::ElementExt;
use utilities::filter::Filter;

fn default_name() -> String { "No Reply".to_string() }


#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
/// The configuration for the E-Mails
pub struct Config {
    /// The address to send them as.
    pub address: String,
    /// The password to the account.
    pub password: String,
    /// The Server at which to log in.
    pub server: String,
    /// The name under which to send the E-Mails as.
    /// Defaults to "No Reply".
    #[serde(default="default_name")]
    pub name: String,
    /// A list of subscribers to send the E-Mails to.
    #[serde(alias="subscribed", alias="notify", alias="alert")]
    pub subscribers: Vec<Subscriber>,
    /// The filter to apply to Notifications.
    #[serde(default)]
    pub filter: Filter,
}
impl Default for Config {
    fn default() -> Self {
        error!("No information provided for E-Mail notifications. Please add the required config to the config file.");
        Self {
            address: String::new(),
            password: String::new(),
            server: String::new(),
            name: default_name(),
            subscribers: Vec::new(),
            filter: Filter::default(),
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
/// A Subscriber to E-Mail updates.
/// This can either be a basic string (the E-Mail), which receives all notifications, or a more
/// customized subscriber with additional filtering (with the fields "email" and "filter"
pub enum Subscriber {
    /// Just an E-Mail address without additional filtering.
    #[serde(untagged)]
    Default(String),
    /// For when this subscriber has additional filters applied.
    #[serde(untagged)]
    Custom {
        /// The E-Mail to which to send the E-Mails to.
        #[serde(alias="address", alias="mail", alias="to")]
        email: String,
        /// Additional filter to apply.
        #[serde(default)]
        filter: Filter,
    },
}
impl Subscriber {
    /// Returns the E-Mail for this [`Subscriber`]
    #[must_use]
    pub const fn get_email(&self) -> &String {
        match self {
            Subscriber::Default(address) => address,
            Subscriber::Custom { email, .. } => email,
        }
    }
    /// checks whether the subscriber allows receiving this specific notification.
    #[must_use]
    pub fn allows(&self, notification: &Notification) -> bool {
        match self {
            Subscriber::Custom { filter, .. } => filter.allows(notification),
            Subscriber::Default(_) => true,
        }
    }
}

struct NotificationProvider {
    server_handle: Handle,
    config: Arc<RwLock<Config>>,
    credentials: lettre::transport::smtp::authentication::Credentials,
}

/// Component to send E-Mail notification for when something changes.
pub struct EmailNotifications {
    config: Arc<RwLock<Config>>,
}
impl base::Component for EmailNotifications {
    const ID: &'static str = "email";
    type Config = utilities::config::Notification<Config>;
    type ConfigError = !;

    fn new(config: Self::Config, _handle: Handle) -> Result<Self, Self::ConfigError> {
        Ok(Self {
            config: Arc::new(RwLock::new(config.notification)),
        })
    }

    type InitializationError = !;

    fn init(&mut self, init_handle: InitHandle, handle: Handle) -> Result<(), Self::InitializationError> {
        let config = self.config.read();
        init_handle.add_notification_provider(NotificationProvider {
            server_handle: handle,
            config: self.config.clone(),
            credentials: lettre::transport::smtp::authentication::Credentials::new(
                config.address.clone(),
                config.password.clone(),
            ),
        });
        Ok(())
    }

    fn reconfigure(&mut self, config: Self::Config) -> Result<(), Self::ConfigError> {
        *self.config.write() = config.notification;
        Ok(())
    }
}
impl base::NotificationProvider for NotificationProvider {
    fn notify(&self, notification: Notification) {
        let config = self.config.read();
        if !config.filter.allows(&notification) { return; }
        let element = self.server_handle.get_element(&notification.element_id)
            .expect("received notification for non-existent element?!?");
        let name = element.name()
            .unwrap_or_else(|| Box::from(&*notification.element_id));
        let (subject, body) = get_subject_and_body(&notification, &name, &notification.element_id);
        if let Err(e) = self.send_message(subject, &body, &notification, &config) {
            error!("error sending E-Mail: {e}");
        }
    }
}
impl NotificationProvider {
    fn send_message(&self, subject: String, body: &str, notification: &Notification, config: &Config) -> Result<(), Box<dyn std::error::Error>> {
        use lettre::Transport;
        trace!("sending email: {:?}", body);
        let mailer = lettre::transport::smtp::SmtpTransport::relay(&config.server)?
            .credentials(self.credentials.clone())
            .build();
        let builder_preset = lettre::Message::builder()
            .from(format!("{} <{}>", config.name, config.address).parse()?)
            .subject(subject)
            .header(lettre::message::header::ContentType::TEXT_HTML);
        for target in &config.subscribers {
            if !target.allows(notification) { continue; }
            trace!("sending email to {}", target.get_email());
            mailer.send(&builder_preset.clone()
                .to(target.get_email().parse()?)
                .body(body.to_string())?)?;
        }
        Ok(())
    }
}
fn get_subject_and_body(notification: &Notification, name: &str, id: &str) -> (String, String) {
    if let Some(res) = extract_online_status_subject_and_body(notification, name, id) {
        return res;
    }
    match &notification.change {
        Change::New(val) => (
            format!("{name} just got the attribute {}", notification.attribute_id),
            format!("The new value of {name}(<code>{}</code>) for {} is: {}", notification.attribute_id, notification.element_id, val)
        ),
        Change::Change(old, new) => (
            format!("{} of {name} just changed value", notification.attribute_id),
            format!("{} of {name} just changed from {old} to {new}", notification.attribute_id)
        ),
        Change::Delete(old) => (
            format!("{} of {name} just got deleted", notification.attribute_id),
            format!("{} of {name} just got deleted ({old})", notification.attribute_id)
        )
    }
}
fn extract_online_status_subject_and_body(notification: &Notification, name: &str, id: &str) -> Option<(String, String)> {
    if &*notification.attribute_id != utilities::ONLINE_ATTRIBUTE_ID { return None; }
    let value = notification.change.new_value()?;
    let new_status = utilities::Status::try_from(&**value)
        .ok()?;
    Some(match new_status {
        utilities::Status::Online => (
            format!("{name} just went online"),
            format!(r"<h1>{name} (<code>{id}</code>) just went online.</h1> Everything is fine :)")
        ),
        utilities::Status::Degraded => (
            format!("{name}'s perfomance degraded"),
            format!(r"<h1>{name} (<code>{id}</code>) just went to degraded perfomance.</h1> It might require your attention")
        ),
        utilities::Status::Offline => (
            format!("{name} just went offline"),
            format!(r"<h1>{name} (<code>{id}</code>) just went offline.</h1> Might require attention.")
        ),
        stat => { error!("missed online status {stat}"); return None }
    })
}