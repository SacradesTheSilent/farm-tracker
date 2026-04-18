use yew::prelude::*;

#[derive(Clone, PartialEq)]
struct Stage {
    name: &'static str,
    count: u32,
    color: &'static str,
}

#[derive(Clone, PartialEq)]
enum View {
    Connect,
    Dashboard(Vec<Stage>),
}

#[function_component(App)]
fn app() -> Html {
    let view = use_state(|| View::Connect);
    let api_key = use_state(String::new);
    let error = use_state(|| Option::<String>::None);

    let oninput = {
        let api_key = api_key.clone();
        Callback::from(move |e: InputEvent| {
            let el: web_sys::HtmlInputElement = e.target_unchecked_into();
            api_key.set(el.value());
        })
    };

    let on_connect = {
        let view = view.clone();
        let api_key = api_key.clone();
        let error = error.clone();
        Callback::from(move |_: MouseEvent| {
            if (*api_key).trim().is_empty() {
                error.set(Some("API key required".into()));
                return;
            }
            error.set(None);
            view.set(View::Dashboard(vec![
                Stage { name: "Fresh Logins", count: 142, color: "#4ade80" },
                Stage { name: "Verified",     count: 98,  color: "#60a5fa" },
                Stage { name: "Processing",   count: 67,  color: "#f59e0b" },
                Stage { name: "Yew Farm",     count: 41,  color: "#a78bfa" },
            ]));
        })
    };

    let on_disconnect = {
        let view = view.clone();
        let api_key = api_key.clone();
        Callback::from(move |_: MouseEvent| {
            view.set(View::Connect);
            api_key.set(String::new());
        })
    };

    html! {
        <div id="root">
            <header>
                <h1>{"ETERNAL FARM"}</h1>
                <p class="subtitle">{"Pipeline Tracker"}</p>
            </header>
            <main>
            {
                match &*view {
                    View::Connect => html! {
                        <div class="connect-panel">
                            <p class="funnel-desc">{"Fresh Logins \u{2192} Yew Farm funnel"}</p>
                            <div class="form-row">
                                <input
                                    type="password"
                                    placeholder="Paste API key..."
                                    value={(*api_key).clone()}
                                    oninput={oninput}
                                    class="api-input"
                                    autocomplete="off"
                                />
                                <button onclick={on_connect} class="connect-btn">{"CONNECT"}</button>
                            </div>
                            if let Some(err) = &*error {
                                <p class="error">{err}</p>
                            }
                        </div>
                    },
                    View::Dashboard(stages) => {
                        let total = stages.first().map(|s| s.count).unwrap_or(1) as f64;
                        let stages = stages.clone();
                        html! {
                            <div class="dashboard">
                                <p class="funnel-desc">{"Fresh Logins \u{2192} Yew Farm funnel"}</p>
                                <div class="funnel">
                                    { stages.iter().map(|s| {
                                        let pct = (s.count as f64 / total * 100.0).round() as u32;
                                        html! {
                                            <div class="funnel-stage">
                                                <div class="stage-info">
                                                    <span class="stage-name">{s.name}</span>
                                                    <span class="stage-count" style={format!("color:{}", s.color)}>{s.count}</span>
                                                </div>
                                                <div class="stage-bar-wrap">
                                                    <div
                                                        class="stage-bar"
                                                        style={format!("width:{}%;background:{}", pct, s.color)}
                                                    />
                                                </div>
                                            </div>
                                        }
                                    }).collect::<Html>() }
                                </div>
                                <button onclick={on_disconnect} class="disconnect-btn">{"DISCONNECT"}</button>
                            </div>
                        }
                    }
                }
            }
            </main>
        </div>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
