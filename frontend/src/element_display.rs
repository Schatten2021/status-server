use bytecode::ByteCode;
use yew::Html;
use api_types::AttributeValue;

#[derive(Debug, Properties, PartialEq)]
pub struct Props {
    pub element: crate::status::Element,
    pub id: String,
}

#[function_component(ElementDisplay)]
pub fn element_display(props: &Props) -> Html {
    let name = match props.element.attributes.get("name") {
        Some(AttributeValue::Custom(ByteCode::String(name))) => name,
        _ => &props.id,
    };
    html!{
        <div class={if props.element.online {"element element-online"} else { "element element-offline" }}>
            <h2><b class={if props.element.online { "status-online status" } else { "status-offline status" }}>{"⬤"}</b>{"   "}{name}</h2>
            <div class="attributes">{
                props.element.attributes.iter()
                    .filter(|(id, _)| !matches!(id.as_str(), "name"))
                    .map(|(a, b)| (a.clone(), b.clone()))
                    .map(|(id, val)| html!(<AttributeDisplay id={id} value={val}/>))
                    .collect::<Html>()
            }</div>
        </div>
    }
}
#[derive(Debug, Properties, PartialEq)]
pub struct AttributeDisplayProps {
    id: String,
    value: AttributeValue,
}
#[function_component(AttributeDisplay)]
fn display_attribute(props: &AttributeDisplayProps) -> Html {
    let rendered_value = render_attr_value(&props.value);
    html!{
        <div class="attr">{&props.id}{": "}{rendered_value}</div>
    }
}
fn render_attr_value(value: &AttributeValue) -> String {
    match value {
        AttributeValue::Marker => String::new(),
        AttributeValue::Custom(inner) => inner.to_string(),
        AttributeValue::Timestamp(dt) => <chrono::DateTime<chrono::Local>>::from(*dt)
            .format("%d.%m.%Y %H:%M:%S%.3f").to_string(),
        AttributeValue::Percentage(val) => format!("{:.2}%", val * 100.0),
        AttributeValue::History(history) => {
            use std::fmt::Write;
            let mut res = String::new();
            for (timestamp, value) in history {
                writeln!(res, "{}: {},",
                         <chrono::DateTime<chrono::Local>>::from(*timestamp)
                             .format("%d.%m.%Y %H:%M:%S%.3f").to_string(),
                         render_attr_value(value)
                ).expect("unable to build history string");
            }
            res
        }
        _ => todo!("unmatched attribute value!")
    }
}