use futures_util::stream::SplitSink;
use futures_util::SinkExt;
use gloo_net::websocket::futures::WebSocket;
use gloo_net::websocket::Message;
use crate::state::AppState;
use yew::html::Scope;
use yew::{html, Context, Html};
use crate::login_prompt;

pub struct Global {
    logged_in: bool,
    state: AppState,
    upstream_socket: Option<SplitSink<WebSocket, gloo_net::websocket::Message>>,
}
pub enum GlobalMessage {
    Authenticated(String),
    OverwriteState(api_types::States),
    WsMessage(api_types::websocket::Message),
    WsOpened(SplitSink<WebSocket, gloo_net::websocket::Message>),
}
impl yew::Component for Global {
    type Message = GlobalMessage;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        let link = ctx.link().clone();
        wasm_bindgen_futures::spawn_local(initiate(link.clone(), None));
        wasm_bindgen_futures::spawn_local(start_listening(link.clone()));
        Self {
            logged_in: false,
            state: AppState::default(),
            upstream_socket: None,
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            GlobalMessage::Authenticated(session_id) => {
                trace!("authenticated successfully");
                self.logged_in = true;
                wasm_bindgen_futures::spawn_local(initiate(ctx.link().clone(), Some(session_id.clone())));
                if let Some(mut upstream) = self.upstream_socket.take() {
                    let msg = api_types::websocket::UpstreamMessage::Login(session_id.clone());
                    let serialized = serde_json::to_string(&msg).unwrap();
                    let link = ctx.link().clone();
                    wasm_bindgen_futures::spawn_local(async move {
                        if let Err(e) = upstream.send(Message::Text(serialized)).await {
                            error!("error logging in with websocket: {e}");
                        }
                        link.send_message(GlobalMessage::WsOpened(upstream));
                    });
                }
            }
            GlobalMessage::OverwriteState(data) => {
                debug!("received new state");
                trace!("new state: {data:?}");
                self.state.overwrite(data);
                trace!("updated state: {:?}", self.state);
            }
            GlobalMessage::WsMessage(msg) => {
                self.state.handle(msg);
            }
            GlobalMessage::WsOpened(sink) => {
                self.upstream_socket = Some(sink);
                return false;
            },
        }
        true
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        debug!("rerendering global view");
        let html = self.state.data.read().values()
            .map(|elem| html!{ <crate::element_display::ElementDisplay element={elem.clone()} /> })
            .collect::<Html>();
        if self.logged_in {
            html
        } else {
            html!{<>
                {html}
                <login_prompt::LoginPrompt on_login={ctx.link().callback(GlobalMessage::Authenticated)}/>
            </>}
        }
    }
}
async fn initiate(link: Scope<Global>, session_id: Option<String>) {
    use api_types::{ApiResponse, States};
    let initial: ApiResponse<States> = if let Some(id) = session_id {
        gloo_net::http::Request::post("/api/current")
            .json(&api_types::auth::Authentication { session_id: id }).unwrap()
            .send().await
    } else {
        gloo_net::http::Request::get("/api/current")
            .send().await
    }.expect("unable to send request to `/api/current`")
        .json().await.expect("unable to read api response from `/api/current`");
    let data = match initial {
        ApiResponse::Ok(v) => v,
        ApiResponse::ServerError(e) => {
            error!("server error `{}`: {}", e.id, e.message);
            let _ = web_sys::window().unwrap()
                .alert_with_message(&format!("unable to get initial state due to a server error: `{}`.", e.id));
            return;
        }
        ApiResponse::ClientError(()) => {
            error!("something went wrong in the client");
            return;
        }
    };
    link.send_message(GlobalMessage::OverwriteState(data));
}
async fn start_listening(link: Scope<Global>) {
    use futures_util::StreamExt;
    let (host, secure) = {
        let window = web_sys::window().unwrap();
        let location = window.location();
        (location.host().unwrap_or_default(), location.protocol().unwrap_or_default().starts_with("https"))
    };
    let url = format!("{}://{host}/api/ws", if secure { "wss" } else { "ws" });
    let websocket = gloo_net::websocket::futures::WebSocket::open(&url)
        .expect("unable to open websocket");
    let (sink, mut stream) = websocket.split();
    link.send_message(GlobalMessage::WsOpened(sink));
    while let Some(Ok(message)) = stream.next().await {
        let message = match message {
            Message::Text(msg) => {
                trace!("received websocket message: {msg}");
                match serde_json::from_str(&msg) {
                    Ok(v) => v,
                    Err(e) => {
                        error!("error deserializing message from websocket: {e}");
                        continue;
                    }
                }
            }
            Message::Bytes(_) => {
                error!("received bytes message...");
                continue;
            }
        };
        link.send_message(GlobalMessage::WsMessage(message));
    }
}