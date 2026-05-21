use leptos::*;
use serde::{Deserialize, Serialize};
use reqwest::*;



#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LogEntry {
    pub id: String,
    pub timestamp: String,
    pub severity: String,
    pub name: String,
    pub message: String,

}



async fn fetch_logs() -> Vec<LogEntry> {
    let response = reqwest::get("http://localhost:4000/logs").await;
    match response {
        Ok(res) => res.json::<Vec<LogEntry>>().await.unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

#[component]
fn App() -> impl IntoView {

    let (heartbeat, set_heartbeat) = create_signal(0);

    #[cfg(target_arch = "wasm32")]
    {
        use gloo_timers::callback::Interval;
        let _clock = Interval::new(5_000, move || {
            set_heartbeat.update(|n| *n +=1);
        });
        std::mem::forget(_clock);
    }

    let log_resource = create_resource(move || heartbeat.get(), |_| fetch_logs());

    view! {
        <main style="max-width: 1200px; margin: 0 auto; padding: 20px; font-famil: sans-serif;" >
            <header style="border-bottom: 2px solid #eaeaea; padding-bottom: 15px; margin-bottom: 20px;">
                <h1>"Distributed Log Monitoring System"</h1>
            </header>
            <Suspense fallback=move || view! {<p>"Syncing data warehouse..."</p> }>
                {move || {
                    log_resource.get().map(|logs| {
                        view! {
                            <table style="width: 100%; border-collapse: collapse; text-align: left;">
                                <thead>
                                    <tr style="background-color: #f8f9fa; border-bottom: 2px solid #dee2e6;">
                                        <th style="padding: 12px;">"Timestamp"</th>
                                        <th style="padding: 12px;">"Component"</th>
                                        <th style="padding: 12px;">"Severity"</th>
                                        <th style="padding: 12px;">"Message"</th>
                                    </tr>
                                    </thead>
                                    <tbody>
                                {logs.into_iter().map(|log| {
                                    let severity_style = match log.severity.to_uppercase().as_str() {
                                        "CRITICAL" => "background-color: #f8d7da; color: #721c24; font-weight: bold; ",
                                        "WARNING" => "background-color: #fff3cd; color: #856404;",
                                        _ => "background-color: #e2e3e5; color: #383d41;",
                                    };

                                    view! { 
                                        <tr style="border-bottom: 1px solid #dee2e6;">
                                            <td style="padding: 12px; font-family: monospace; color:#666;">{log.timestamp}</td>
                                            <td style="padding: 12px; font-weight: bold;">{log.name}</td>
                                            <td style="padding: 12px;">
                                                <span style=format!("padding: 4px 8px; border-radius: 4px; font-size: 0.85em; {}", severity_style)>
                                                    {log.severity}
                                                </span>
                                            </td>
                                            <td style="padding: 12px; color: #333;">{log.message}</td>
                                            </tr>
                                    }
                                }).collect_view()}
                                </tbody>
                                </table>
                            }
                        })
                    }}   
                     
            </Suspense>
        </main>
    }
}




fn main() {
    mount_to_body(|| view! { <App/> })
}