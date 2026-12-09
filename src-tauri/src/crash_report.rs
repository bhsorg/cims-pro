use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;

const DEFAULT_REPORT_API_URL: &str = "https://lvimspro.smplus.in/api/crash-reports";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingCrashReport {
    pub app_name: String,
    pub app_version: String,
    pub os: String,
    pub pc_name: String,
    pub error_message: String,
    pub stack_trace: String,
    pub occurred_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrashReportInput {
    pub report_type: String,
    pub error_message: String,
    pub stack_trace: String,
    pub screen: String,
    pub user_note: String,
    pub occurred_at: String,
    pub pc_name: Option<String>,
    pub endpoint_url: Option<String>,
    pub api_token: Option<String>,
}

fn crash_log_path() -> PathBuf {
    let base = if cfg!(target_os = "windows") {
        let program_data = std::env::var("ProgramData")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .map(PathBuf::from);
        if let Some(pd) = program_data {
            let dir = pd.join("cims-pro").join("logs");
            if std::fs::create_dir_all(&dir).is_ok() {
                return dir.join("pending-crash.json");
            }
        }
        std::env::var("LOCALAPPDATA")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
    } else {
        std::env::temp_dir()
    };
    let dir = base.join("cims-pro").join("logs");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("pending-crash.json")
}

/// Installs a global Rust panic hook that persists crash details to disk so the
/// next launch can prompt the user to send the report to the server.
pub fn install_panic_hook() {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "Unexpected application panic".to_string()
        };

        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown location".to_string());

        let backtrace = std::backtrace::Backtrace::force_capture();
        let pc_name = std::env::var("COMPUTERNAME")
            .or_else(|_| std::env::var("HOSTNAME"))
            .unwrap_or_else(|_| "Unknown-PC".to_string());

        let payload = PendingCrashReport {
            app_name: "cims-pro".to_string(),
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            os: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
            pc_name,
            error_message: msg,
            stack_trace: format!("at {}\n{}", location, backtrace),
            occurred_at: chrono_now_iso(),
        };

        if let Ok(json) = serde_json::to_string_pretty(&payload) {
            let _ = std::fs::write(crash_log_path(), json);
        }

        prev(info);
    }));
}

fn chrono_now_iso() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("unix:{}", secs)
}

#[tauri::command]
pub fn get_pending_crash_report() -> Option<PendingCrashReport> {
    let path = crash_log_path();
    let content = std::fs::read_to_string(&path).ok()?;
    serde_json::from_str::<PendingCrashReport>(&content).ok()
}

#[tauri::command]
pub fn dismiss_pending_crash_report() {
    let _ = std::fs::remove_file(crash_log_path());
}

#[tauri::command]
pub async fn submit_crash_report(report: CrashReportInput) -> Result<String, String> {
    let url = report
        .endpoint_url
        .as_deref()
        .map(str::trim)
        .filter(|u| !u.is_empty())
        .map(ToString::to_string)
        .or_else(|| {
            option_env!("CRASH_REPORT_URL")
                .map(str::trim)
                .filter(|u| !u.is_empty())
                .map(ToString::to_string)
        })
        .or_else(|| {
            option_env!("API_BASE_URL")
                .map(str::trim)
                .filter(|u| !u.is_empty())
                .map(|b| {
                    let clean = b.trim_end_matches('/');
                    let clean = clean.strip_suffix("/api").unwrap_or(clean);
                    format!("{}/api/crash-reports", clean)
                })
        })
        .unwrap_or_else(|| DEFAULT_REPORT_API_URL.to_string());

    let pc_name = report
        .pc_name
        .filter(|s| !s.trim().is_empty())
        .or_else(|| std::env::var("COMPUTERNAME").ok())
        .unwrap_or_else(|| "Unknown-PC".to_string());

    let body = serde_json::json!({
        "app_name": "cims-pro",
        "app_version": env!("CARGO_PKG_VERSION"),
        "os": format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        "pc_name": pc_name,
        "report_type": report.report_type,
        "error_message": report.error_message,
        "stack_trace": report.stack_trace,
        "screen": report.screen,
        "user_note": report.user_note,
        "occurred_at": report.occurred_at,
    });

    let api_token = report
        .api_token
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(ToString::to_string)
        .or_else(|| {
            option_env!("CRASH_REPORT_TOKEN")
                .or(option_env!("API_TOKEN"))
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(ToString::to_string)
        })
        .or_else(|| {
            std::env::var("CRASH_REPORT_TOKEN")
                .or_else(|_| std::env::var("API_TOKEN"))
                .ok()
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
        });

    let is_local_dev = url.contains("://localhost")
        || url.contains("://127.0.0.1")
        || url.contains(".test/")
        || url.ends_with(".test");

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .danger_accept_invalid_certs(is_local_dev)
        .build()
        .map_err(|e| format!("Failed to initialize HTTP client: {}", e))?;

    let mut req = client.post(&url).json(&body);
    if let Some(token) = api_token {
        req = req.bearer_auth(token);
    }

    let resp = req
        .send()
        .await
        .map_err(|e| format!("Could not reach report server ({}): {}", url, e))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(format!("Server returned HTTP {}: {}", status, text));
    }

    let _ = std::fs::remove_file(crash_log_path());
    Ok("Report sent to server successfully.".to_string())
}

#[tauri::command]
pub fn save_crash_report_file(content: String) -> Result<String, String> {
    let desktop = std::env::var("USERPROFILE")
        .ok()
        .map(|p| PathBuf::from(p).join("Desktop"))
        .filter(|p| p.exists())
        .unwrap_or_else(std::env::temp_dir);

    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let file_path = desktop.join(format!("cims-pro-report-{}.txt", secs));

    std::fs::write(&file_path, content)
        .map_err(|e| format!("Failed to save report file: {}", e))?;

    Ok(file_path.to_string_lossy().to_string())
}
