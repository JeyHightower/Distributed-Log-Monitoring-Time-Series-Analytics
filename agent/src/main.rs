use shared::{LogEntry, LogSeverity};
use chrono::Local;
use sysinfo::System;
use std::time::Duration;

#[tokio::main]
async fn main () {
    println!("Local System Monitoring Agent is starting up...");

    let client = reqwest::Client::new();
    let mut sys = System::new_all();
    sys.refresh_all();
    println!("System monitoring initialized. Ready to beigin collection.");


    loop {
        sys.refresh_cpu_usage();
        sys.refresh_memory();

        let cpu_usage = sys.global_cpu_info().cpu_usage();
        let total_mem= sys.total_memory();
        let available_mem = sys.available_memory();
        let used_mem_pct = ((total_mem - available_mem) as f32 / total_mem as f32) * 100.0;

        println!("Metrics sampled -> CPU: {:.1}%, RAM: {:.1}%", cpu_usage, used_mem_pct); 

        let severity = if cpu_usage > 80.0 || used_mem_pct > 90.0 {
            LogSeverity::Critical
        } else  if cpu_usage > 50.0 || used_mem_pct > 70.0 {
            LogSeverity::Warning
        } else {
            LogSeverity::Info
        };

        let log_message = format!(
            "Hardware Snapshot - CPU Utilization as {:.1}%, Memory Usage at {:.1}%",
            cpu_usage, used_mem_pct
        );

        let entry = LogEntry {
            id: "agent-1".to_string(),
            timestamp: Local::now().to_rfc3339(),
            severity,
            name: "Local-mac-agent".to_string(),
            message:log_message,
        };

        let response = client
            .post("http://localhost:4000/process")
            .json(&entry)
            .send()
            .await;

        match response {
            Ok(res) => {
                if res.status().is_success(){
                    println!("Successfully broadcasted metrics packet to backend")
                } else {
                    println!("Backend responded with an error status: {}", res.status());
                }
            }
            Err(err) => {
                println!("Failed to reach monitoring backend: {}. Is the server running?", err);
            }
        }


        tokio::time::sleep(Duration::from_secs(5)).await;
    }
}