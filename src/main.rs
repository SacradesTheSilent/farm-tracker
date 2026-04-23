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

const BAN_HISTORY: [(&str, u32); 7] = [
    ("Apr 17", 8),
    ("Apr 18", 5),
    ("Apr 19", 11),
    ("Apr 20", 7),
    ("Apr 21", 9),
    ("Apr 22", 6),
    ("Apr 23", 4),
];

const PROFIT_PER_ACCOUNT: f64 = 12.50;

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
                        let active = stages.last().map(|s| s.count).unwrap_or(0) as f64;
                        let stages = stages.clone();

                        let total_bans: u32 = BAN_HISTORY.iter().map(|(_, c)| c).sum();
                        let avg_daily_bans = total_bans as f64 / BAN_HISTORY.len() as f64;
                        let max_bans = BAN_HISTORY.iter().map(|(_, c)| *c).max().unwrap_or(1);

                        let current_daily = active * PROFIT_PER_ACCOUNT;
                        let proj_7d_active = (active - avg_daily_bans * 7.0).max(0.0);
                        let proj_14d_active = (active - avg_daily_bans * 14.0).max(0.0);
                        let proj_7d_earnings: f64 = (1..=7)
                            .map(|d| (active - avg_daily_bans * d as f64).max(0.0) * PROFIT_PER_ACCOUNT)
                            .sum();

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

                                <div class="section-divider" />

                                <p class="section-label">{"BAN HISTORY — LAST 7 DAYS"}</p>
                                <div class="ban-chart">
                                    { BAN_HISTORY.iter().map(|(day, count)| {
                                        let height_pct = (*count as f64 / max_bans as f64 * 100.0).round() as u32;
                                        html! {
                                            <div class="ban-col">
                                                <div class="ban-bar-wrap">
                                                    <div class="ban-bar" style={format!("height:{}%", height_pct)} />
                                                </div>
                                                <span class="ban-count">{count}</span>
                                                <span class="ban-day">{*day}</span>
                                            </div>
                                        }
                                    }).collect::<Html>() }
                                </div>

                                <div class="section-divider" />

                                <p class="section-label">{"PROFIT PROJECTION"}</p>
                                <div class="proj-grid">
                                    <div class="proj-stat">
                                        <span class="proj-label">{"Avg Bans / Day"}</span>
                                        <span class="proj-value" style="color:#f85149">{format!("{:.1}", avg_daily_bans)}</span>
                                    </div>
                                    <div class="proj-stat">
                                        <span class="proj-label">{"Today's Profit"}</span>
                                        <span class="proj-value" style="color:#4ade80">{format!("${:.0}", current_daily)}</span>
                                    </div>
                                    <div class="proj-stat">
                                        <span class="proj-label">{"Active in 7d"}</span>
                                        <span class="proj-value" style="color:#60a5fa">{format!("{:.0}", proj_7d_active)}</span>
                                    </div>
                                    <div class="proj-stat">
                                        <span class="proj-label">{"Active in 14d"}</span>
                                        <span class="proj-value" style="color:#a78bfa">{format!("{:.0}", proj_14d_active)}</span>
                                    </div>
                                    <div class="proj-stat proj-wide">
                                        <span class="proj-label">{"7-Day Projected Earnings"}</span>
                                        <span class="proj-value" style="color:#fbbf24">{format!("${:.0}", proj_7d_earnings)}</span>
                                    </div>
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
