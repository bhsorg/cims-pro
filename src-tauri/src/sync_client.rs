// sync_client.rs — Lightweight CIMS Worker sync client for ims-pro Hub (port 8356)
// Pulls filtered student/exam/fee/business data and pushes student exam records,
// login_history, and student password changes.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{Row, SqlitePool};
use tauri::Emitter;
use tokio::sync::Mutex;
use tokio::time::{sleep, Duration};

use crate::{connect_sqlite, ensure_cims_sqlite_schema};

fn default_ui_mode() -> String {
    "cims".to_string()
}

fn default_exit_password() -> String {
    "EXIT".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CimsHubConfig {
    pub paired: bool,
    pub hub_url: String,
    pub shop_code: String,
    pub machine_hash: String,
    pub token: String,
    pub db_path: String,
    pub last_seq: i64,
    pub last_sync_at: Option<String>,
    #[serde(default = "default_ui_mode")]
    pub ui_mode: String,
    #[serde(default = "default_exit_password")]
    pub exit_password: String,
}

pub struct SyncClientState {
    pub config: CimsHubConfig,
    pub is_syncing: bool,
    pub loop_running: bool,
}

impl SyncClientState {
    pub fn new() -> Self {
        Self {
            config: CimsHubConfig::default(),
            is_syncing: false,
            loop_running: false,
        }
    }
}

pub type SharedSyncState = Arc<Mutex<SyncClientState>>;

fn normalize_url(raw: &str) -> String {
    let s = raw.trim().trim_end_matches('/');
    if s.contains("://") {
        s.to_string()
    } else {
        format!("http://{}", s)
    }
}

pub fn default_cims_db_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(prog_data) = std::env::var("ProgramData") {
            let dir = PathBuf::from(prog_data).join("cims-pro").join("data");
            let _ = std::fs::create_dir_all(&dir);
            return dir.join("cims.sqlite");
        }
    }
    let dir = std::env::temp_dir().join("cims-pro-data");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("cims.sqlite")
}

fn config_file_path() -> PathBuf {
    default_cims_db_path()
        .parent()
        .unwrap_or_else(|| std::path::Path::new("."))
        .join("hub_config.json")
}

pub fn load_hub_config() -> CimsHubConfig {
    let path = config_file_path();
    if let Ok(raw) = std::fs::read_to_string(path) {
        if let Ok(cfg) = serde_json::from_str::<CimsHubConfig>(&raw) {
            return cfg;
        }
    }
    CimsHubConfig::default()
}

pub fn save_hub_config(cfg: &CimsHubConfig) -> Result<(), String> {
    let path = config_file_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let raw = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    std::fs::write(path, raw).map_err(|e| e.to_string())
}

async fn ensure_cims_sync_meta(pool: &SqlitePool) -> Result<(), String> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS cims_sync_outbox (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            table_name TEXT NOT NULL,
            sync_uid TEXT NOT NULL,
            op TEXT NOT NULL,
            payload TEXT NOT NULL,
            created_at TEXT DEFAULT (datetime('now','localtime'))
        )",
    )
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// Queue a local change (from student exam submit, password change, or login_history)
/// to be pushed to the ims-pro Hub.
pub async fn queue_cims_outbox(
    pool: &SqlitePool,
    table_name: &str,
    sync_uid: &str,
    op: &str,
    payload: &Value,
) -> Result<(), String> {
    ensure_cims_sync_meta(pool).await?;
    sqlx::query(
        "INSERT INTO cims_sync_outbox (table_name, sync_uid, op, payload) VALUES (?, ?, ?, ?)",
    )
    .bind(table_name)
    .bind(sync_uid)
    .bind(op)
    .bind(payload.to_string())
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn json_val_to_opt_str(v: &Value) -> Option<String> {
    match v {
        Value::Null => None,
        Value::String(s) => Some(s.clone()),
        Value::Bool(b) => Some(if *b { "1" } else { "0" }.to_string()),
        Value::Number(n) => Some(n.to_string()),
        other => Some(other.to_string()),
    }
}

async fn table_columns(pool: &SqlitePool, table: &str) -> Vec<String> {
    let sql = format!("PRAGMA table_info(\"{}\")", table.replace('"', ""));
    let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
        .fetch_all(pool)
        .await
        .unwrap_or_default();
    rows.into_iter()
        .filter_map(|r| r.try_get::<String, _>("name").ok())
        .collect()
}

async fn upsert_row(
    pool: &SqlitePool,
    table: &str,
    row: &Value,
    cols_cache: &mut HashMap<String, Vec<String>>,
) -> Result<(), String> {
    let parsed_storage: Value;
    let target_row = if let Some(s) = row.as_str() {
        parsed_storage = serde_json::from_str::<Value>(s).unwrap_or(Value::Null);
        &parsed_storage
    } else {
        row
    };
    let obj = match target_row.as_object() {
        Some(o) => o,
        None => return Ok(()),
    };
    if !cols_cache.contains_key(table) {
        let cols = table_columns(pool, table).await;
        cols_cache.insert(table.to_string(), cols);
    }
    let local_cols = match cols_cache.get(table) {
        Some(c) if !c.is_empty() => c,
        _ => return Ok(()),
    };

    let mut use_cols: Vec<String> = Vec::new();
    let mut vals: Vec<Option<String>> = Vec::new();
    for (k, v) in obj {
        if local_cols.iter().any(|c| c == k) {
            use_cols.push(k.clone());
            vals.push(json_val_to_opt_str(v));
        }
    }
    if use_cols.is_empty() {
        return Ok(());
    }

    let qt = format!("\"{}\"", table.replace('"', ""));
    let col_list = use_cols
        .iter()
        .map(|c| format!("\"{}\"", c.replace('"', "")))
        .collect::<Vec<_>>()
        .join(", ");
    let placeholders = vec!["?"; use_cols.len()].join(", ");
    let has_id = use_cols.iter().any(|c| c == "id");
    let sql = if has_id {
        let updates = use_cols
            .iter()
            .filter(|c| c.as_str() != "id")
            .map(|c| {
                let qc = format!("\"{}\"", c.replace('"', ""));
                format!("{qc} = excluded.{qc}")
            })
            .collect::<Vec<_>>()
            .join(", ");
        if updates.is_empty() {
            format!("INSERT OR IGNORE INTO {qt} ({col_list}) VALUES ({placeholders})")
        } else {
            format!("INSERT INTO {qt} ({col_list}) VALUES ({placeholders}) ON CONFLICT(\"id\") DO UPDATE SET {updates}")
        }
    } else {
        format!("INSERT OR IGNORE INTO {qt} ({col_list}) VALUES ({placeholders})")
    };

    let mut q = sqlx::query(sqlx::AssertSqlSafe(sql));
    for v in vals {
        q = q.bind(v);
    }
    q.execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

async fn delete_row_by_uid(pool: &SqlitePool, table: &str, sync_uid: &str) -> Result<(), String> {
    let cols = table_columns(pool, table).await;
    if !cols.iter().any(|c| c == "sync_uid") {
        return Ok(());
    }
    let qt = format!("\"{}\"", table.replace('"', ""));
    let sql = format!("DELETE FROM {qt} WHERE sync_uid = ?");
    let _ = sqlx::query(sqlx::AssertSqlSafe(sql)).bind(sync_uid).execute(pool).await;
    Ok(())
}

pub async fn test_hub_ping(hub_url: &str) -> Result<Value, String> {
    let url = format!("{}/api/hub/ping", normalize_url(hub_url));
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Hub unreachable: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("Hub returned HTTP {}", resp.status()));
    }
    resp.json::<Value>().await.map_err(|e| e.to_string())
}

pub async fn pair_and_bootstrap(
    hub_url: &str,
    shop_code: &str,
    machine_hash: &str,
    device_name: &str,
    state: &SharedSyncState,
) -> Result<CimsHubConfig, String> {
    let base_url = normalize_url(hub_url);
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;

    let auth_resp = client
        .post(format!("{}/api/cims/auth", base_url))
        .json(&json!({
            "shopCode": shop_code.trim(),
            "machineHash": machine_hash.trim(),
            "deviceName": device_name.trim(),
        }))
        .send()
        .await
        .map_err(|e| format!("Failed to reach Hub: {}", e))?;

    let auth_json: Value = auth_resp.json().await.map_err(|e| e.to_string())?;
    if let Some(err) = auth_json.get("error").and_then(|v| v.as_str()) {
        return Err(err.to_string());
    }
    let token = auth_json
        .get("token")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Hub did not return a token".to_string())?
        .to_string();

    let db_path = default_cims_db_path().to_string_lossy().to_string();
    let pool = connect_sqlite(&db_path).await?;
    ensure_cims_sqlite_schema(&pool).await?;
    ensure_cims_sync_meta(&pool).await?;

    let boot_resp = client
        .post(format!("{}/api/cims/bootstrap", base_url))
        .json(&json!({
            "token": token,
            "machineHash": machine_hash.trim(),
        }))
        .send()
        .await
        .map_err(|e| format!("Bootstrap failed: {}", e))?;

    let boot_json: Value = boot_resp.json().await.map_err(|e| e.to_string())?;
    if let Some(err) = boot_json.get("error").and_then(|v| v.as_str()) {
        return Err(err.to_string());
    }

    let mut cols_cache = HashMap::new();
    if let Some(tables) = boot_json.get("tables").and_then(|v| v.as_object()) {
        for (table, rows_val) in tables {
            if let Some(rows) = rows_val.as_array() {
                for r in rows {
                    let _ = upsert_row(&pool, table, r, &mut cols_cache).await;
                }
            }
        }
    }

    let last_seq = boot_json.get("lastSeq").and_then(|v| v.as_i64()).unwrap_or(0);
    let ui_mode = boot_json
        .get("uiMode")
        .and_then(|v| v.as_str())
        .unwrap_or("cims")
        .to_string();
    let exit_password = boot_json
        .get("exitPassword")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("EXIT")
        .to_string();
    let now_str = chrono_now_local();
    let cfg = CimsHubConfig {
        paired: true,
        hub_url: base_url,
        shop_code: shop_code.trim().to_string(),
        machine_hash: machine_hash.trim().to_string(),
        token,
        db_path,
        last_seq,
        last_sync_at: Some(now_str),
        ui_mode,
        exit_password,
    };
    save_hub_config(&cfg)?;

    {
        let mut s = state.lock().await;
        s.config = cfg.clone();
    }

    Ok(cfg)
}

fn chrono_now_local() -> String {
    // Simple ISO-like timestamp without pulling extra chrono dep in cims-pro
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format!("{}", secs)
}

fn is_token_error(v: &Value) -> bool {
    v.get("error")
        .and_then(|e| e.as_str())
        .map(|s| {
            let lower = s.to_ascii_lowercase();
            lower.contains("token") || lower.contains("expired") || lower.contains("unauthorized")
        })
        .unwrap_or(false)
}

async fn refresh_hub_token(
    client: &reqwest::Client,
    cfg: &mut CimsHubConfig,
) -> Result<String, String> {
    if cfg.hub_url.trim().is_empty() || cfg.shop_code.trim().is_empty() || cfg.machine_hash.trim().is_empty() {
        return Err("Missing Hub pairing info for token refresh".to_string());
    }
    let resp = client
        .post(format!("{}/api/cims/auth", cfg.hub_url))
        .json(&json!({
            "shopCode": cfg.shop_code.trim(),
            "machineHash": cfg.machine_hash.trim(),
            "deviceName": "CIMS Client",
        }))
        .send()
        .await
        .map_err(|e| format!("Failed to reach Hub for token refresh: {}", e))?;

    let v: Value = resp.json().await.map_err(|e| e.to_string())?;
    if let Some(err) = v.get("error").and_then(|x| x.as_str()) {
        return Err(err.to_string());
    }
    let new_token = v
        .get("token")
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Hub did not return a refreshed token".to_string())?
        .to_string();

    cfg.token = new_token.clone();
    let _ = save_hub_config(cfg);
    Ok(new_token)
}

async fn post_hub_with_refresh<F>(
    client: &reqwest::Client,
    cfg: &mut CimsHubConfig,
    endpoint: &str,
    build_body: F,
) -> Result<Value, String>
where
    F: Fn(&str, &str) -> Value,
{
    let url = format!("{}{}", cfg.hub_url, endpoint);
    let resp = client
        .post(&url)
        .json(&build_body(&cfg.token, &cfg.machine_hash))
        .send()
        .await
        .map_err(|e| format!("Failed to reach Hub: {}", e))?;
    let v: Value = resp.json().await.map_err(|e| e.to_string())?;

    if is_token_error(&v) && refresh_hub_token(client, cfg).await.is_ok() {
        let retry_resp = client
            .post(&url)
            .json(&build_body(&cfg.token, &cfg.machine_hash))
            .send()
            .await
            .map_err(|e| format!("Failed to reach Hub: {}", e))?;
        return retry_resp.json::<Value>().await.map_err(|e| e.to_string());
    }

    Ok(v)
}

pub async fn run_sync_cycle(state: &SharedSyncState, app: Option<&tauri::AppHandle>) -> Result<(), String> {
    // SQLite-only: in central MySQL mode every PC uses the shared DB directly,
    // so hub replication would only churn a local SQLite copy nobody reads.
    if !crate::configured_db_type_is_sqlite() {
        return Ok(());
    }
    let cfg = {
        let mut s = state.lock().await;
        if !s.config.paired || s.is_syncing {
            return Ok(());
        }
        s.is_syncing = true;
        s.config.clone()
    };

    let res = run_sync_inner(cfg.clone(), state).await;

    {
        let mut s = state.lock().await;
        s.is_syncing = false;
    }

    if let (Ok((updated, ui_mode)), Some(app_handle)) = (&res, app) {
        if *updated {
            let _ = app_handle.emit("sync:updated", json!({}));
        }
        let _ = app_handle.emit("sync:ui-mode", json!({ "uiMode": ui_mode }));
    }

    res.map(|_| ())
}

async fn run_sync_inner(mut cfg: CimsHubConfig, state: &SharedSyncState) -> Result<(bool, String), String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;

    let pool = connect_sqlite(&cfg.db_path).await?;
    ensure_cims_sync_meta(&pool).await?;

    // 1. Push pending outbox items to Hub
    let outbox_rows = sqlx::query(
        "SELECT id, table_name, sync_uid, op, payload FROM cims_sync_outbox ORDER BY id ASC LIMIT 50",
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    if !outbox_rows.is_empty() {
        let mut ids = Vec::new();
        let mut changes = Vec::new();
        for r in outbox_rows {
            let id: i64 = r.get("id");
            let table_name: String = r.get("table_name");
            let sync_uid: String = r.get("sync_uid");
            let op: String = r.get("op");
            let payload_str: String = r.get("payload");
            let payload: Value = serde_json::from_str(&payload_str).unwrap_or(Value::Null);
            ids.push(id);
            changes.push(json!({
                "table": table_name,
                "syncUid": sync_uid,
                "op": op,
                "payload": payload,
            }));
        }

        if let Ok(json_res) = post_hub_with_refresh(&client, &mut cfg, "/api/cims/push", |tok, mh| {
            json!({
                "token": tok,
                "machineHash": mh,
                "changes": changes,
            })
        })
        .await
        {
            if json_res.get("ok").and_then(|v| v.as_bool()) == Some(true) {
                for id in ids {
                    let _ = sqlx::query("DELETE FROM cims_sync_outbox WHERE id = ?")
                        .bind(id)
                        .execute(&pool)
                        .await;
                }
            }
        }
    }

    // 2. If last_seq == 0, run a clean bootstrap snapshot so IDs and all rows match Hub 1:1
    let mut any_pulled = false;
    let mut cols_cache = HashMap::new();
    if cfg.last_seq == 0 {
        let boot_json = post_hub_with_refresh(&client, &mut cfg, "/api/cims/bootstrap", |tok, mh| {
            json!({
                "token": tok,
                "machineHash": mh,
            })
        })
        .await
        .map_err(|e| {
            let _ = save_hub_config(&cfg);
            e
        })?;
        if let Some(err) = boot_json.get("error").and_then(|v| v.as_str()) {
            return Err(err.to_string());
        }
        if let Some(tables) = boot_json.get("tables").and_then(|v| v.as_object()) {
            for (table, rows_val) in tables {
                let qt = format!("\"{}\"", table.replace('"', ""));
                let _ = sqlx::query(sqlx::AssertSqlSafe(format!("DELETE FROM {qt}")))
                    .execute(&pool)
                    .await;
                if let Some(rows) = rows_val.as_array() {
                    for r in rows {
                        let _ = upsert_row(&pool, table, r, &mut cols_cache).await;
                    }
                }
            }
            any_pulled = true;
        }
        if let Some(seq) = boot_json.get("lastSeq").and_then(|v| v.as_i64()) {
            cfg.last_seq = seq;
        }
        if let Some(mode) = boot_json.get("uiMode").and_then(|v| v.as_str()) {
            cfg.ui_mode = mode.to_string();
        }
        if let Some(pw) = boot_json.get("exitPassword").and_then(|v| v.as_str()) {
            if !pw.trim().is_empty() {
                cfg.exit_password = pw.trim().to_string();
            }
        }
    } else {
        // Pull incremental changes from Hub
        for _ in 0..10 {
        let after_seq = cfg.last_seq;
        let pull_json = post_hub_with_refresh(&client, &mut cfg, "/api/cims/pull", |tok, mh| {
            json!({
                "token": tok,
                "machineHash": mh,
                "afterSeq": after_seq,
            })
        })
        .await?;
        if let Some(err) = pull_json.get("error").and_then(|v| v.as_str()) {
            return Err(err.to_string());
        }

        let changes = pull_json
            .get("changes")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        for ch in &changes {
            let table = ch.get("table").and_then(|v| v.as_str()).unwrap_or("");
            let op = ch.get("op").and_then(|v| v.as_str()).unwrap_or("upsert");
            let sync_uid = ch.get("syncUid").and_then(|v| v.as_str()).unwrap_or("");
            if op == "delete" {
                let _ = delete_row_by_uid(&pool, table, sync_uid).await;
            } else if let Some(payload) = ch.get("payload") {
                let _ = upsert_row(&pool, table, payload, &mut cols_cache).await;
            }
            any_pulled = true;
        }

        let next_seq = pull_json
            .get("nextSeq")
            .and_then(|v| v.as_i64())
            .unwrap_or(cfg.last_seq);
        if next_seq > cfg.last_seq {
            cfg.last_seq = next_seq;
        }
        if let Some(mode) = pull_json.get("uiMode").and_then(|v| v.as_str()) {
            cfg.ui_mode = mode.to_string();
        }
        if let Some(pw) = pull_json.get("exitPassword").and_then(|v| v.as_str()) {
            if !pw.trim().is_empty() {
                cfg.exit_password = pw.trim().to_string();
            }
        }

        let has_more = pull_json
            .get("hasMore")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if !has_more {
            break;
        }
        }
    }

    let ui_mode = cfg.ui_mode.clone();
    cfg.last_sync_at = Some(chrono_now_local());
    let _ = save_hub_config(&cfg);
    {
        let mut s = state.lock().await;
        s.config = cfg;
    }

    Ok((any_pulled, ui_mode))
}

/// Query Hub for today's total lab usage across all PCs + daily_lab_minutes + active session PC.
#[derive(Debug, Clone)]
pub struct HubUsageToday {
    pub used_minutes: i64,
    pub daily_lab_minutes: Option<i64>,
    pub remaining_seconds: Option<i64>,
    pub active_session_pc: Option<String>,
    pub server_time: Option<String>,
    pub practical_time: Option<String>,
    pub schedule_end_time: Option<String>,
    pub schedule_blocked: Option<String>,
}

pub async fn fetch_hub_usage_today(
    cfg: &CimsHubConfig,
    user_id: i64,
    pc_name: Option<&str>,
    pc_user_name: Option<&str>,
) -> Option<HubUsageToday> {
    if !cfg.paired {
        return None;
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(3))
        .build()
        .ok()?;
    let mut local_cfg = cfg.clone();
    let v = post_hub_with_refresh(&client, &mut local_cfg, "/api/cims/usage-today", |tok, mh| {
        json!({
            "token": tok,
            "machineHash": mh,
            "userId": user_id,
            "pcName": pc_name.unwrap_or(""),
            "pcUserName": pc_user_name.unwrap_or(""),
        })
    })
    .await
    .ok()?;
    let _date = v.get("serverDate")?.as_str()?;
    let used_minutes = v.get("usedMinutes")?.as_i64().unwrap_or(0);
    let daily_lab_minutes = v.get("dailyLabMinutes").and_then(|x| x.as_i64());
    let remaining_seconds = v.get("remainingSeconds").and_then(|x| x.as_i64());
    let active_session_pc = v
        .get("activeSessionPc")
        .and_then(|x| x.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let server_time = v
        .get("serverTime")
        .and_then(|x| x.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let practical_time = v
        .get("practicalTime")
        .and_then(|x| x.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let schedule_end_time = v
        .get("scheduleEndTime")
        .and_then(|x| x.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let schedule_blocked = v
        .get("scheduleBlocked")
        .and_then(|x| x.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    Some(HubUsageToday {
        used_minutes,
        daily_lab_minutes,
        remaining_seconds,
        active_session_pc,
        server_time,
        practical_time,
        schedule_end_time,
        schedule_blocked,
    })
}

pub fn spawn_background_sync(state: SharedSyncState, app: tauri::AppHandle) {
    // SQLite-only gate: do not even spawn the loop in central MySQL mode.
    // (Hub auth/usage/schedule calls and the port-9001 WebSocket are separate
    // and keep working in both modes.)
    if !crate::configured_db_type_is_sqlite() {
        return;
    }
    tokio::spawn(async move {
        {
            let mut s = state.lock().await;
            if s.loop_running {
                return;
            }
            s.loop_running = true;
        }
        loop {
            let _ = run_sync_cycle(&state, Some(&app)).await;
            // 30s + up to 10s jitter so all PCs do not sync on the same tick.
            let jitter_secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| (d.subsec_millis() % 10) as u64)
                .unwrap_or(0);
            sleep(Duration::from_secs(30 + jitter_secs)).await;
        }
    });
}

pub async fn verify_terminal_with_hub(
    cfg: &CimsHubConfig,
    pc_name: &str,
    ip_address: &str,
    machine_no: i64,
    machine_code: &str,
) -> Result<bool, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .map_err(|e| e.to_string())?;
    let mut local_cfg = cfg.clone();
    let v = post_hub_with_refresh(&client, &mut local_cfg, "/api/cims/verify-terminal", |tok, mh| {
        json!({
            "token": tok,
            "machineHash": mh,
            "pcName": pc_name,
            "ipAddress": ip_address,
            "machineNo": machine_no,
            "machineCode": machine_code,
        })
    })
    .await?;
    if let Some(err) = v.get("error").and_then(|x| x.as_str()) {
        return Err(err.to_string());
    }
    Ok(v.get("verified").and_then(|x| x.as_bool()).unwrap_or(false))
}

pub async fn fetch_hub_desktop_highlight(cfg: &CimsHubConfig) -> Option<Value> {
    if cfg.hub_url.trim().is_empty() || cfg.token.trim().is_empty() {
        return None;
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(4))
        .build()
        .ok()?;
    let mut local_cfg = cfg.clone();
    let v = post_hub_with_refresh(&client, &mut local_cfg, "/api/cims/desktop-highlight", |tok, mh| {
        json!({
            "token": tok,
            "machineHash": mh,
        })
    })
    .await
    .ok()?;
    if v.get("error").is_some() {
        return None;
    }
    Some(v)
}

pub async fn fetch_hub_vocabulary(
    cfg: &CimsHubConfig,
    search: &str,
    category: &str,
    limit: i64,
    offset: i64,
) -> Result<Value, String> {
    if cfg.hub_url.trim().is_empty() || cfg.token.trim().is_empty() {
        return Err("Hub is not paired/configured for vocabulary sync.".to_string());
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(6))
        .build()
        .map_err(|e| e.to_string())?;
    let mut local_cfg = cfg.clone();
    let v = post_hub_with_refresh(&client, &mut local_cfg, "/api/cims/vocabulary", |tok, mh| {
        json!({
            "token": tok,
            "machineHash": mh,
            "search": search,
            "category": category,
            "limit": limit,
            "offset": offset,
        })
    })
    .await?;
    if let Some(err) = v.get("error").and_then(|x| x.as_str()) {
        return Err(err.to_string());
    }
    Ok(v)
}
