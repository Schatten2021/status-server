use serde::Deserialize;
use std::rc::Rc;
use bytecode::ByteCode;
use jiff::Timestamp;
use jiff::tz::TimeZone;
use yew::{function_component, Properties, Html, html};
use crate::state::Attribute;

#[derive(Debug, Properties)]
pub struct Props {
    pub id: Rc<str>,
    pub value: Attribute,
}
impl PartialEq for Props {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && 
            Rc::ptr_eq(&self.value, &other.value) &&
            self.value.write().update()
    }
}
#[function_component(AttributeDisplay)]
pub fn attribute_display(props: &Props) -> Html {
    render(props)
}
fn render(props: &Props) -> Html {
    debug!("rerendering attribute");
    match (&*props.id, &props.value.read().data) {
        ("minecraft.favicon", ByteCode::String(content)) => html!{
            <img src={content.clone()}/>
        },
        ("minecraft.last_seen", v) |
        ("website.last_seen", v) |
        ("miner.last_seen", v) => {
            let timestamp = match Timestamp::deserialize(v) {
                Ok(v) => v,
                Err(e) => {
                    error!("unable to deserialize timestamp: {e}");
                    return html!{};
                },
            };
            let zoned = timestamp.to_zoned_datetime(TimeZone::system());
            let formatted = zoned.strftime("%d.%m.%Y %H:%M:%S%.3f").to_string();
            html!{ <div class="attr">{props.id.clone()}{": "}{formatted}</div>}
        }
        (_, val) => {
            let rendered_value = val.to_string();
            html! { <div class="attr">{props.id.clone()}{": "}{rendered_value}</div> }
        }
    }
}
