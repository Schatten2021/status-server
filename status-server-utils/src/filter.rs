//! utilities to enable easier filtering of messages for [`server::StatusProvider`].

use base::{Notification, Change};
use std::hash::Hash;
use std::sync::Arc;
use crate::{Status, ONLINE_ATTRIBUTE_ID};

const fn always() -> bool { true }

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, Default)]
/// A fully configurable filter.
///
/// Allows filtering for different components, entities & messages, down to the id of a changed attribute.
pub struct Filter {
    #[serde(alias="components", alias="component-id", alias="component_id", alias="source", alias="source-id", alias="source_id")]
    #[serde(default)]
    /// [`SingleFilter`] filtering the id of the component that caused the [`Notification`].
    pub component: SingleFilter<Box<str>>,

    #[serde(default)]
    #[serde(alias="entities", alias="entity-id", alias="entity_id",
        alias="element", alias="elements", alias="element-id", alias="element_id")]
    /// [`SingleFilter`] filtering the id of the target entity of the [`Notification`].
    pub entity: SingleFilter<Box<str>>,

    #[serde(alias="state-change",
        alias="state", alias="states",
        alias="status", alias="statuses", alias="stati",
        alias="change", alias="changes")]
    #[serde(default)]
    /// [`SingleFilter`] filtering the state changes.
    pub state_changes: SingleFilter<StateChange>,
}
impl Filter {
    /// whether the filter allows the given message.
    #[must_use]
    pub fn allows(&self, message: &Notification) -> bool {
        self.entity.allows(&message.element_id) &&
            self.state_changes.allows(message)
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
/// Filter filtering a single type of item.
pub struct SingleFilter<ItemType> {
    #[serde(alias="allow", alias="allowed", alias="enable", alias="enabled", alias="whitelisted",
        alias="accept", alias="accepts", alias="accepted")]
    #[serde(default="Vec::new")]
    /// Whitelist of things to specifically allow.
    pub whitelist: Vec<ItemType>,
    #[serde(alias="deny", alias="denied", alias="denies", alias="disable", alias="disabled", alias="blacklisted",
        alias="disallow", alias="disallowed", alias="disallows")]
    #[serde(default="Vec::new")]
    /// Blacklist of things to block.
    pub blacklist: Vec<ItemType>,

    /// Whether to accept values per default or to reject them.
    ///
    /// Changes the behavior of the filter.
    #[serde(default)]
    #[serde(alias="default", alias="mode")]
    pub priority: FilterPriority,
}
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
/// What of the filter to prioritize.
pub enum FilterPriority {
    /// Prioritizes the whitelist.
    ///
    /// This makes it so that the [`SingleFilter`] accepts values by default and only rejects values
    /// if they are in the blacklist.
    #[serde(alias="allow", alias="accept", alias="explicit-blacklist", alias="explicit_blacklist")]
    #[default]
    Whitelist,
    /// Prioritizes the blacklist
    ///
    /// This makes it so that the [`SingleFilter`] accepts values by default and only accepts values
    /// if they are in the whitelist.
    #[serde(alias="disallow", alias="deny", alias="explicit-whitelist", alias="explicit_whitelist")]
    Blacklist
}
impl<T> Default for SingleFilter<T> {
    fn default() -> Self {
        Self {
            whitelist: Vec::new(),
            blacklist: Vec::new(),
            priority: FilterPriority::Whitelist,
        }
    }
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all="snake_case")]
/// Identifies a change in state for filtering.
pub enum StateChange {
    #[serde(alias="attribute")]
    /// Matches changes to the attributes of an element. See [`AttributeChange`] for more infos.
    AttributeChange(AttributeChange),

    #[serde(alias="online", alias="online-state", alias="online_state")]
    /// matches changes to the online state.
    OnlineStateChange(OnlineStateChange)
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all="snake_case")]
/// changes to the online state.
pub enum OnlineStateChange {
    /// matches any online state change
    Any,

    /// when the server went online
    #[serde(alias="up")]
    Online,

    /// when the server went offline
    #[serde(alias="down")]
    Offline,

    /// When the server didn't quite go offline but isn't online either.
    Degraded,
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, Hash)]
/// Matches when attributes of an element change.
pub struct AttributeChange {
    /// The ID of the attribute to match.
    #[serde(flatten)]
    pub id: Option<AttributeIdMatcher>,

    #[serde(default)]
    /// The actual element being matched.
    pub event: AttributeEvent,
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, Hash, Default)]
/// Matches an AttributeId.
pub struct AttributeIdMatcher {
    /// The id of the attribute.
    pub id: String,

    #[serde(default="always")]
    /// whether to match the id exactly (no children)
    pub exact: bool,
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, Hash, Default)]
#[serde(rename_all="snake_case")]
/// Events that can happen to an attribute.
pub enum AttributeEvent {
    #[default]
    /// Match any change to the attribute.
    Any,
    /// Match the creation of a new attribute.
    Create,
    /// Match the change of an attribute.
    Change,
    /// Match the deletion of an attribute.
    Delete,
}
impl<Item> SingleFilter<Item> {
    /// checks whether the filter allows the given input.
    pub fn allows<V: ?Sized>(&self, input: &V) -> bool
    where Item: Filtering<V> {
        match self.priority {
            FilterPriority::Whitelist => self.whitelisted(input) || !self.blacklisted(input),
            FilterPriority::Blacklist => self.whitelisted(input) && !self.blacklisted(input)
        }
    }
    /// checks whether the input is whitelisted
    pub fn whitelisted<V: ?Sized>(&self, input: &V) -> bool
    where Item: Filtering<V> {
        self.whitelist.iter().any(|f| f.matches(input))
    }
    /// checks whether the input is blacklisted
    pub fn blacklisted<V: ?Sized>(&self, input: &V) -> bool
    where Item: Filtering<V> {
        self.blacklist.iter().any(|f| f.matches(input))
    }

}
/// Helper trait for usage with [`SingleFilter`].
///
/// Implemented by default for types that implement [`Eq`].
pub trait Filtering<Input: ?Sized> {
    /// Check whether the value matches given the configuration of `self`.
    fn matches(&self, value: &Input) -> bool;
}
impl<T: Eq> Filtering<T> for T {
    fn matches(&self, value: &T) -> bool {
        self == value
    }
}
impl Filtering<Arc<str>> for Box<str> {
    fn matches(&self, value: &Arc<str>) -> bool {
        **self == **value
    }
}
impl Filtering<str> for String {
    fn matches(&self, value: &str) -> bool {
        self == value
    }
}
impl Filtering<Status> for OnlineStateChange {
    fn matches(&self, value: &Status) -> bool {
        match self {
            OnlineStateChange::Any => true,
            OnlineStateChange::Online => value.is_online(),
            OnlineStateChange::Offline => value.is_offline(),
            OnlineStateChange::Degraded => matches!(value, Status::Degraded),
        }
    }
}
impl Filtering<Notification> for StateChange {
    fn matches(&self, notification: &Notification) -> bool {

        match self {
            Self::OnlineStateChange(filter)=> {
                if &*notification.attribute_id != ONLINE_ATTRIBUTE_ID { return false; }
                let Some(new_val) = notification.change.new_value() else { return false; };
                let Ok(status) = Status::try_from(&**new_val) else { return false; };
                filter.matches(&status)
            },
            Self::AttributeChange(change) => {
                change.matches(notification)
            }
        }
    }
}
impl Filtering<Notification> for AttributeChange {
    fn matches(&self, value: &Notification) -> bool {
        self.id.as_ref().is_none_or(|v| v.matches(&*value.attribute_id)) &&
            self.event.matches(&value.change)
    }
}
impl Filtering<String> for AttributeIdMatcher {
    fn matches(&self, value: &String) -> bool {
        self.matches(&**value)
    }
}
impl Filtering<str> for AttributeIdMatcher {
    fn matches(&self, value: &str) -> bool {
        if self.exact {
            self.id == value
        } else {
            value.starts_with(&self.id) && (value.len() == self.id.len() || value[self.id.len()..].starts_with('.'))
        }
    }
}
impl Filtering<Change> for AttributeEvent {
    fn matches(&self, value: &Change) -> bool {
        matches!((self, value),
            (Self::Any, _) |
            (Self::Create, Change::New(_)) |
            (Self::Change, Change::Change(_, _)) |
            (Self::Delete, Change::Delete(_))
        )
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::parse_test;
    use toml::toml;
    macro_rules! behavior_test {
        ($(#[$meta:meta])* $test_name:ident($test_type:ty: $conf:expr)::$func:ident: $($target_result:ident $check:expr),* $(,)?) => {
            $(#[$meta])*
            #[test]
            fn $test_name() {
                let item = <$test_type as ::serde::Deserialize>::deserialize($conf).expect(concat!("unable to load config `", stringify!($conf), "`"));
                let mut success = true;
                $(success &= {
                    const SHOULD_MATCH: bool = behavior_test!(@internal:target_result $target_result);
                    if item.$func(&$check) == SHOULD_MATCH {
                        true
                    } else {
                        if !SHOULD_MATCH {
                            eprintln!("\x1b[1;31m[UNWANTED BEHAVIOR]\x1b[0m matched `{}` to config `{}` despite expecting it not to.\x1b[0m", stringify!($check), stringify!($conf));
                        } else {
                            eprintln!("\x1b[1;31m[UNWANTED BEHAVIOR]\x1b[0m didn't match `{}` for config `{}` despite expecting it to.\x1b[0m", stringify!($check), stringify!($conf));
                        }
                        false
                    }
                };)*
                if !success {
                    panic!("behavior test failed.");
                }
            }
        };
        (@internal:target_result success)  => {true};
        (@internal:target_result allow)  => {true};
        (@internal:target_result allows)  => {true};
        (@internal:target_result accept)  => {true};
        (@internal:target_result accepts)  => {true};
        (@internal:target_result matches)  => {true};

        (@internal:target_result failure)  => {false};
        (@internal:target_result deny)  => {false};
        (@internal:target_result denies)  => {false};

    }
    mod filter {
        use super::*;
        mod parse {
            use super::*;
            parse_test!(empty(Filter): toml::Table::new() => Filter {
                component: SingleFilter::default(),
                entity: SingleFilter::default(),
                state_changes: SingleFilter::default(),
            });
            parse_test!(component(Filter): toml!{
                component.allow = ["foo"]
                component.deny = ["bar"]
                component.default = "deny"
            } => Filter {
                component: SingleFilter {
                    whitelist: vec!["foo".to_string().into_boxed_str()],
                    blacklist: vec!["bar".to_string().into_boxed_str()],
                    priority: FilterPriority::Blacklist
                },
                entity: SingleFilter::default(),
                state_changes: SingleFilter::default(),
            });
            parse_test!(entity(Filter): toml!{
                entity.allow = ["foo"]
                entity.deny = ["bar"]
                entity.default = "deny"
            } => Filter {
                component: SingleFilter::default(),
                entity: SingleFilter {
                    whitelist: vec!["foo".to_string().into_boxed_str()],
                    blacklist: vec!["bar".to_string().into_boxed_str()],
                    priority: FilterPriority::Blacklist
                },
                state_changes: SingleFilter::default(),
            });
            parse_test!(mixed(Filter): toml!{
                component.allow = ["foo"]
                entity.deny = ["bar"]
                state.default = "deny"
            } => Filter {
                component: SingleFilter {
                    whitelist: vec!["foo".to_string().into_boxed_str()],
                    blacklist: vec![],
                    priority: FilterPriority::Whitelist,
                },
                entity: SingleFilter {
                    whitelist: vec![],
                    blacklist: vec!["bar".to_string().into_boxed_str()],
                    priority: FilterPriority::Whitelist,
                },
                state_changes: SingleFilter {
                    whitelist: vec![],
                    blacklist: vec![],
                    priority: FilterPriority::Blacklist,
                }
            });
        }
        mod behavior {
            use super::*;
            use std::sync::Arc;
            use base::{Notification, Change};
            use bytecode::ByteCode;
            behavior_test!(test1(Filter: toml!{
                entity.allow = ["foo", "bar"]
                entity.deny = ["bar"]
                entity.default = "deny"
                state.allow = [
                    { online = "down" },
                    { attribute.id = "foo", attribute.exact = true },
                    { attribute.id = "bar", attribute.exact = false },
                ]
                state.deny = [ { online = "up" }]
                state.mode = "explicit-whitelist"
            })::allows:
                denies Notification {
                    element: ::base::Element::empty(),
                    element_id: Arc::from("foo"),
                    attribute_id: Arc::from("online"),
                    change: Change::New(Arc::new(ByteCode::Bool(true)))
                },
                allows Notification {
                    element: ::base::Element::empty(),
                    element_id: Arc::from("foo"),
                    attribute_id: Arc::from("online"),
                    change: Change::New(Arc::new(ByteCode::Bool(false))),
                },
                denies Notification {
                    element: ::base::Element::empty(),
                    element_id: Arc::from("smth"),
                    attribute_id: Arc::from("online"),
                    change: Change::New(Arc::new(ByteCode::Bool(false))),
                },
                denies Notification {
                    element: ::base::Element::empty(),
                    element_id: Arc::from("foo"),
                    attribute_id: Arc::from("online"),
                    change: Change::Change(Arc::new(ByteCode::Bool(false)), Arc::new(ByteCode::Bool(true))),
                },
                allows Notification {
                    element: ::base::Element::empty(),
                    element_id: Arc::from("foo"),
                    attribute_id: Arc::from("online"),
                    change: Change::Change(Arc::new(ByteCode::Bool(true)), Arc::new(ByteCode::Bool(false))),
                },
                allows Notification {
                    element: ::base::Element::empty(),
                    element_id: Arc::from("foo"),
                    attribute_id: Arc::from("foo"),
                    change: Change::New(Arc::new(ByteCode::Unit))
                },
                allows Notification {
                    element: ::base::Element::empty(),
                    element_id: Arc::from("foo"),
                    attribute_id: Arc::from("foo"),
                    change: Change::Change(Arc::new(ByteCode::Unit), Arc::new(ByteCode::Unit)),
                },
                allows Notification {
                    element: ::base::Element::empty(),
                    element_id: Arc::from("foo"),
                    attribute_id: Arc::from("foo"),
                    change: Change::Delete(Arc::new(ByteCode::Unit)),
                },
                denies Notification {
                    element: ::base::Element::empty(),
                    element_id: Arc::from("foo"),
                    attribute_id: Arc::from("foo.bar"),
                    change: Change::New(Arc::new(ByteCode::Unit)),
                },
                allows Notification {
                    element: ::base::Element::empty(),
                    element_id: Arc::from("foo"),
                    attribute_id: Arc::from("bar"),
                    change: Change::New(Arc::new(ByteCode::Unit)),
                },
                allows Notification {
                    element: ::base::Element::empty(),
                    element_id: Arc::from("foo"),
                    attribute_id: Arc::from("bar.foo"),
                    change: Change::New(Arc::new(ByteCode::Unit)),
                },
            );
        }
    }
    mod single_filter {
        use super::*;
        mod parse {
            use super::*;
            type Filter = SingleFilter<String>;
            parse_test!(empty(Filter): toml::Table::new() => Filter {
                whitelist: vec![],
                blacklist: vec![],
                priority: FilterPriority::Whitelist
            });
            parse_test!(whitelist(Filter): toml!(allow = ["foo", "bar"]) => Filter {
                whitelist: vec!["foo".to_string(), "bar".to_string()],
                blacklist: vec![],
                priority: FilterPriority::Whitelist,
            });
            parse_test!(blacklist(Filter): toml!(deny = ["foo", "bar"]) => Filter {
                whitelist: vec![],
                blacklist: vec!["foo".to_string(), "bar".to_string()],
                priority: FilterPriority::Whitelist,
            });
            parse_test!(default_deny(Filter): toml!(default = "deny") => Filter {
                whitelist: vec![],
                blacklist: vec![],
                priority: FilterPriority::Blacklist,
            });
            parse_test!(mode_explicit_whitelist(Filter): toml!(mode = "explicit-whitelist") => Filter {
                whitelist: vec![],
                blacklist: vec![],
                priority: FilterPriority::Blacklist,
            });
            parse_test!(combined(Filter): toml!{
                enable = ["foo"]
                disable = ["bar"]
                default = "deny"
            } => Filter {
                whitelist: vec!["foo".to_string()],
                blacklist: vec!["bar".to_string()],
                priority: FilterPriority::Blacklist,
            });
        }
        mod behavior {
            use super::*;
            type Filter = SingleFilter<String>;
            behavior_test!(default(Filter: toml!(deny = []))::allows:
                matches String::new(),
                matches "foo".to_string(),
            );
            behavior_test!(whitelist(Filter: toml!{
                allow = ["foo.bar"]
                deny = ["foo", "foo.bar"]
                default = "allow"
            })::allows:
                matches "bar".to_string(), // check default
                denies "foo".to_string(), // check overwrites
                matches "foo.bar".to_string(), // check prioritizing of whitelist
            );
            behavior_test!(blacklist(Filter: toml!{
                allow = ["foo", "foo.bar"]
                deny = ["foo.bar"]
                default = "deny"
            })::allows:
                denies "bar".to_string(), // check default
                allows "foo".to_string(), // check overwrites
                denies "foo.bar".to_string(), // check prioritizing of blacklist
            );
        }
    }
    mod state_change {
        use super::*;
        // use server::{AttributeValue, NotificationReason};
        mod parse {
            use super::*;
            parse_test!(empty(StateChange): toml::Table::new() => error);
            parse_test!(attribute_change(StateChange): toml!{
                attribute.id = "foo.bar"
                attribute.event = "create"
            } => StateChange::AttributeChange(AttributeChange {
                id: Some(AttributeIdMatcher {
                    id: "foo.bar".to_string(),
                    exact: true,
                }),
                event: AttributeEvent::Create
            }));
            parse_test!(online_state_change(StateChange): toml!{online = "any"} => StateChange::OnlineStateChange(OnlineStateChange::Any));
            parse_test!(online_state_change_up(StateChange): toml!{online = "up"} => StateChange::OnlineStateChange(OnlineStateChange::Online));
            parse_test!(online_state_change_down(StateChange): toml!{online = "down"} => StateChange::OnlineStateChange(OnlineStateChange::Offline));
            parse_test!(multiple(StateChange): toml!{
                online = "any"
                attribute.event = "any"
            } => error);
        }
        mod behavior {
            use super::*;
            use base::Change;
            use std::sync::Arc;
            use bytecode::ByteCode as Value;
            macro_rules! notif {
                ($attr:literal, $change:ident($($value:expr),*)) => {
                    Notification {
                        element: ::base::Element::empty(),
                        element_id: Arc::from(""),
                        attribute_id: Arc::from($attr),
                        change: Change::$change($(Arc::new($value)),*),
                    }
                };
            }
            behavior_test!{attribute_create(StateChange: toml!{
                attribute.event = "create"
            })::matches:
                allows notif!("foo", New(Value::Unit)),
                denies notif!("foo", Change(Value::Unit, Value::Unit)),
                denies notif!("foo", Delete(Value::Unit)),
                allows notif!("online", New(Value::Bool(true))),
                allows notif!("online", New(Value::Bool(false))),
                allows notif!("online", New(Value::String("degraded".to_string()))),
            }
            behavior_test!{attribute_change(StateChange: toml!{
                attribute.event = "change"
            })::matches:
                denies notif!("foo", New(Value::Unit)),
                allows notif!("foo", Change(Value::Unit, Value::Unit)),
                denies notif!("foo", Delete(Value::Unit)),
                denies notif!("online", New(Value::Bool(true))),
                denies notif!("online", New(Value::Bool(false))),
                denies notif!("online", New(Value::String("degraded".to_string()))),
            }
            behavior_test!{attribute_delete(StateChange: toml!{
                attribute.event = "delete"
            })::matches:
                denies notif!("foo", New(Value::Unit)),
                denies notif!("foo", Change(Value::Unit, Value::Unit)),
                allows notif!("foo", Delete(Value::Unit)),
                denies notif!("online", New(Value::Bool(true))),
                denies notif!("online", New(Value::Bool(false))),
                denies notif!("online", New(Value::String("degraded".to_string()))),
            }
            behavior_test!{attribute_edit(StateChange: toml!{
                attribute.event = "any"
            })::matches:
                allows notif!("foo", New(Value::Unit)),
                allows notif!("foo", Change(Value::Unit, Value::Unit)),
                allows notif!("foo", Delete(Value::Unit)),
                allows notif!("online", New(Value::Bool(true))),
                allows notif!("online", New(Value::Bool(false))),
                allows notif!("online", New(Value::String("degraded".to_string()))),
            }
            behavior_test!{online_status_change(StateChange: toml!{
                online = "any"
            })::matches:
                denies notif!("foo", New(Value::Unit)),
                denies notif!("foo", Change(Value::Unit, Value::Unit)),
                denies notif!("foo", Delete(Value::Unit)),
                allows notif!("online", New(Value::Bool(true))),
                allows notif!("online", New(Value::Bool(false))),
                allows notif!("online", New(Value::String("degraded".to_string()))),
            }
            behavior_test!{online_status_change_up(StateChange: toml!{
                online = "up"
            })::matches:
                denies notif!("foo", New(Value::Unit)),
                denies notif!("foo", Change(Value::Unit, Value::Unit)),
                denies notif!("foo", Delete(Value::Unit)),
                allows notif!("online", New(Value::Bool(true))),
                denies notif!("online", New(Value::Bool(false))),
                denies notif!("online", New(Value::String("degraded".to_string()))),
            }
            behavior_test!{online_status_change_down(StateChange: toml!{
                online = "down"
            })::matches:
                denies notif!("foo", New(Value::Unit)),
                denies notif!("foo", Change(Value::Unit, Value::Unit)),
                denies notif!("foo", Delete(Value::Unit)),
                denies notif!("online", New(Value::Bool(true))),
                allows notif!("online", New(Value::Bool(false))),
                denies notif!("online", New(Value::String("degraded".to_string()))),
            }
            behavior_test!{online_status_change_degrade(StateChange: toml!{
                online = "degraded"
            })::matches:
                denies notif!("foo", New(Value::Unit)),
                denies notif!("foo", Change(Value::Unit, Value::Unit)),
                denies notif!("foo", Delete(Value::Unit)),
                denies notif!("online", New(Value::Bool(true))),
                denies notif!("online", New(Value::Bool(false))),
                allows notif!("online", New(Value::String("degraded".to_string()))),
            }
        }
    }
    mod online_state_change {
        use super::*;
        use crate::status::Status;
        // no parsing, because that's trivial.
        mod behavior {
            use super::*;
            behavior_test!(online(OnlineStateChange: toml::Value::String("up".to_string()))::matches:
                allows Status::Online,
                denies Status::Offline,
                denies Status::Degraded,
            );
            behavior_test!(offline(OnlineStateChange: toml::Value::String("down".to_string()))::matches:
                denies Status::Online,
                allows Status::Offline,
                denies Status::Degraded,
            );
            behavior_test!(degraded(OnlineStateChange: toml::Value::String("degraded".to_string()))::matches:
                denies Status::Online,
                denies Status::Offline,
                allows Status::Degraded,
            );
            behavior_test!(any(OnlineStateChange: toml::Value::String("any".to_string()))::matches:
                allows Status::Online,
                allows Status::Offline,
                allows Status::Degraded,
            );
        }
    }
    mod attribute_change {
        use super::*;
        mod parse {
            use super::*;
            parse_test!(all_present(AttributeChange): toml!{
                id = "foo"
                exact = false
                event = "create"
            } => AttributeChange {
                id: Some(AttributeIdMatcher {
                    id: "foo".to_string(),
                    exact: false,
                }),
                event: AttributeEvent::Create,
            });
            parse_test!(empty(AttributeChange): toml::Table::new() => AttributeChange {
                id: None,
                event: AttributeEvent::Any,
            });
            parse_test!(id_only(AttributeChange): toml!(id="foo") => AttributeChange {
                id: Some(AttributeIdMatcher {
                    id: "foo".to_string(),
                    exact: true,
                }),
                event: AttributeEvent::Any,
            });
            parse_test!(id_exact(AttributeChange): toml!{
                id="foo"
                exact=false
            } => AttributeChange {
                id: Some(AttributeIdMatcher {
                    id: "foo".to_string(),
                    exact: false,
                }),
                event: AttributeEvent::Any,
            });
            parse_test!(event_only(AttributeChange): toml!(event="create") => AttributeChange {
                id: None,
                event: AttributeEvent::Create,
            });

        }
    }
    mod attribute_id_matcher {
        use super::*;
        mod parse {
            use super::*;

            parse_test!(empty(AttributeIdMatcher): toml::Table::new() => error);
            parse_test!(id(AttributeIdMatcher): toml!(id="foo") => AttributeIdMatcher {
                id: "foo".to_string(),
                exact: true,
            });
            parse_test!(exact_only(AttributeIdMatcher): toml!(exact=false) => error);
            parse_test!(exact(AttributeIdMatcher): toml!{
                id="foo"
                exact=false
            } => AttributeIdMatcher {
                id: "foo".to_string(),
                exact: false,
            });
        }
        mod behavior {
            use super::*;

            behavior_test!(exact(AttributeIdMatcher: toml!{
                id="foo"
                exact=true
            })::matches:
                allows "foo".to_string(),
                denies "foo.bar".to_string(),
                denies "bar".to_string(),
            );
            behavior_test!(fuzzy(AttributeIdMatcher: toml!{
                id="foo"
                exact=false
            })::matches:
                allows "foo".to_string(),
                allows "foo.bar".to_string(),
                denies "bar".to_string(),
            );
        }
    }
    mod attribute_event {
        use super::*;
        // No parsing, because that's trivial.
        macro_rules! change {
            ($change:ident($($value:ident),*)) => {
                ::base::Change::$change($(::std::sync::Arc::new(::bytecode::ByteCode::$value)),*)
            };
        }
        mod behavior {
            use super::*;
            behavior_test!(create(AttributeEvent: toml::Value::String("create".to_string()))::matches:
                allows change!(New(Unit)),
                denies change!(Change(Unit, Unit)),
                denies change!(Delete(Unit)),
            );
            behavior_test!(change(AttributeEvent: toml::Value::String("change".to_string()))::matches:
                denies change!(New(Unit)),
                allows change!(Change(Unit, Unit)),
                denies change!(Delete(Unit)),
            );
            behavior_test!(delete(AttributeEvent: toml::Value::String("delete".to_string()))::matches:
                denies change!(New(Unit)),
                denies change!(Change(Unit, Unit)),
                allows change!(Delete(Unit)),
            );
            behavior_test!(any(AttributeEvent: toml::Value::String("any".to_string()))::matches:
                allows change!(New(Unit)),
                allows change!(Change(Unit, Unit)),
                allows change!(Delete(Unit)),
            );
        }
    }
}
