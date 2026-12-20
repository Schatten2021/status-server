use std::rc::Rc;
use yew::{function_component, Properties, Html, html};
use crate::state::OnlineState;

#[derive(Debug, Properties)]
pub struct Props {
    pub element: crate::state::Element,
}
impl PartialEq for Props {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.element, &other.element) &&
            self.element.write().update()
    }
}

#[function_component(ElementDisplay)]
pub fn element_display(props: &Props) -> Html {
    debug!("rerendering element");
    let element = props.element.read();
    let element_class = match element.online {
        OnlineState::None => "element",
        OnlineState::Online => "element-online element",
        OnlineState::Offline => "element-offline element",
        OnlineState::Degraded => "element-degraded element",
    };
    let status_class = match element.online {
        OnlineState::None => "status",
        OnlineState::Online => "status-online status",
        OnlineState::Offline => "status-offline status",
        OnlineState::Degraded => "status-degraded status",
    };
    let element_name = element.name.clone();
    html! {
        <div class={element_class}>
            <h2><span class={status_class}>{"⬤"}</span>{"    "}{element_name}</h2>
            <div class="attributes">
                {
                    element.attributes.iter()
                        .map(|(k, v)| html!{< crate::attribute_display::AttributeDisplay id={k.clone()} value={v.clone()} />})
                        .collect::<Html>()
                }
            </div>
        </div>
    }
}