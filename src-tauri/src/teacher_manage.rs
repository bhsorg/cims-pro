use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::Row;

use crate::{connect_sqlite, sync_client};

#[derive(Debug, Serialize)]
pub struct TeacherStudentItem {
    pub id: i64,
    pub student_code: String,
    pub full_name: String,
    pub course_id: Option<i64>,
    pub theory_id: Option<i64>,
    pub practical_id: Option<i64>,
    pub course_name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceEntryInput {
    pub student_id: i64,
    pub course_id: Option<i64>,
    pub theory_id: Option<i64>,
    pub practical_id: Option<i64>,
    pub status: String,
    pub remarks: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionOptionInput {
    pub option_text: String,
    pub option_text_secondary: Option<String>,
    pub is_correct: bool,
}

#[tauri::command]
pub async fn teacher_get_meta(
    db_type: String,
    db_path: String,
) -> Result<serde_json::Value, String> {
    let mut courses = Vec::new();
    let mut theories = Vec::new();
    let mut practicals = Vec::new();
    let mut departments = Vec::new();
    let mut syllabus = Vec::new();

    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        for r in sqlx::query("SELECT id, COALESCE(course_name, '') AS title FROM courses ORDER BY course_name ASC")
            .fetch_all(&pool).await.unwrap_or_default()
        {
            courses.push(json!({
                "id": r.try_get::<i64, _>("id").unwrap_or(0),
                "title": r.try_get::<String, _>("title").unwrap_or_default(),
            }));
        }
        for r in sqlx::query("SELECT id, COALESCE(theory_name, '') AS title FROM theories ORDER BY theory_name ASC")
            .fetch_all(&pool).await.unwrap_or_default()
        {
            theories.push(json!({
                "id": r.try_get::<i64, _>("id").unwrap_or(0),
                "title": r.try_get::<String, _>("title").unwrap_or_default(),
            }));
        }
        for r in sqlx::query("SELECT id, COALESCE(practical_name, '') AS title FROM practicals ORDER BY practical_name ASC")
            .fetch_all(&pool).await.unwrap_or_default()
        {
            practicals.push(json!({
                "id": r.try_get::<i64, _>("id").unwrap_or(0),
                "title": r.try_get::<String, _>("title").unwrap_or_default(),
            }));
        }
        for r in sqlx::query("SELECT id, COALESCE(department_name, '') AS title FROM departments ORDER BY department_name ASC")
            .fetch_all(&pool).await.unwrap_or_default()
        {
            departments.push(json!({
                "id": r.try_get::<i64, _>("id").unwrap_or(0),
                "title": r.try_get::<String, _>("title").unwrap_or_default(),
            }));
        }
        for r in sqlx::query("SELECT id, COALESCE(title, '') AS title FROM syllabus ORDER BY title ASC")
            .fetch_all(&pool).await.unwrap_or_default()
        {
            syllabus.push(json!({
                "id": r.try_get::<i64, _>("id").unwrap_or(0),
                "title": r.try_get::<String, _>("title").unwrap_or_default(),
            }));
        }
        pool.close().await;
    } else {
        let pool = sqlx::MySqlPool::connect(&db_path)
            .await
            .map_err(|e| format!("Database connection error: {}", e))?;
        for r in sqlx::query("SELECT id, COALESCE(course_name, '') AS title FROM courses ORDER BY course_name ASC")
            .fetch_all(&pool).await.unwrap_or_default()
        {
            let id = r.try_get::<i64, _>("id").or_else(|_| r.try_get::<i32, _>("id").map(|v| v as i64)).unwrap_or(0);
            courses.push(json!({ "id": id, "title": r.try_get::<String, _>("title").unwrap_or_default() }));
        }
        for r in sqlx::query("SELECT id, COALESCE(theory_name, '') AS title FROM theories ORDER BY theory_name ASC")
            .fetch_all(&pool).await.unwrap_or_default()
        {
            let id = r.try_get::<i64, _>("id").or_else(|_| r.try_get::<i32, _>("id").map(|v| v as i64)).unwrap_or(0);
            theories.push(json!({ "id": id, "title": r.try_get::<String, _>("title").unwrap_or_default() }));
        }
        for r in sqlx::query("SELECT id, COALESCE(practical_name, '') AS title FROM practicals ORDER BY practical_name ASC")
            .fetch_all(&pool).await.unwrap_or_default()
        {
            let id = r.try_get::<i64, _>("id").or_else(|_| r.try_get::<i32, _>("id").map(|v| v as i64)).unwrap_or(0);
            practicals.push(json!({ "id": id, "title": r.try_get::<String, _>("title").unwrap_or_default() }));
        }
        for r in sqlx::query("SELECT id, COALESCE(department_name, '') AS title FROM departments ORDER BY department_name ASC")
            .fetch_all(&pool).await.unwrap_or_default()
        {
            let id = r.try_get::<i64, _>("id").or_else(|_| r.try_get::<i32, _>("id").map(|v| v as i64)).unwrap_or(0);
            departments.push(json!({ "id": id, "title": r.try_get::<String, _>("title").unwrap_or_default() }));
        }
        for r in sqlx::query("SELECT id, COALESCE(title, '') AS title FROM syllabus ORDER BY title ASC")
            .fetch_all(&pool).await.unwrap_or_default()
        {
            let id = r.try_get::<i64, _>("id").or_else(|_| r.try_get::<i32, _>("id").map(|v| v as i64)).unwrap_or(0);
            syllabus.push(json!({ "id": id, "title": r.try_get::<String, _>("title").unwrap_or_default() }));
        }
        pool.close().await;
    }

    Ok(json!({
        "courses": courses,
        "theories": theories,
        "practicals": practicals,
        "departments": departments,
        "syllabus": syllabus,
    }))
}

#[tauri::command]
pub async fn teacher_get_students(
    db_type: String,
    db_path: String,
) -> Result<Vec<TeacherStudentItem>, String> {
    let sql = "SELECT s.id, COALESCE(s.student_id, '') AS student_code,
                      COALESCE(s.first_name, '') AS first_name,
                      COALESCE(s.middle_name, '') AS middle_name,
                      COALESCE(s.last_name, '') AS last_name,
                      a.course_id, a.theory_id, a.practical_id,
                      COALESCE(c.course_name, '') AS course_name
               FROM institute_students s
               LEFT JOIN institute_academics a ON s.id = a.student_id
               LEFT JOIN courses c ON a.course_id = c.id
               WHERE s.deleted_at IS NULL
               ORDER BY s.first_name ASC, s.id ASC";

    let mut list = Vec::new();
    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let rows = sqlx::query(sql)
            .fetch_all(&pool)
            .await
            .map_err(|e| format!("Database error: {}", e))?;
        pool.close().await;

        for r in rows {
            let fn_str: String = r.try_get("first_name").unwrap_or_default();
            let mn_str: String = r.try_get("middle_name").unwrap_or_default();
            let ln_str: String = r.try_get("last_name").unwrap_or_default();
            let full_name = [fn_str, mn_str, ln_str]
                .into_iter()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            list.push(TeacherStudentItem {
                id: r.try_get("id").unwrap_or(0),
                student_code: r.try_get("student_code").unwrap_or_default(),
                full_name,
                course_id: r.try_get("course_id").ok(),
                theory_id: r.try_get("theory_id").ok(),
                practical_id: r.try_get("practical_id").ok(),
                course_name: r.try_get("course_name").unwrap_or_default(),
            });
        }
    } else {
        let pool = sqlx::MySqlPool::connect(&db_path)
            .await
            .map_err(|e| format!("Database connection error: {}", e))?;
        let rows = sqlx::query(sql)
            .fetch_all(&pool)
            .await
            .map_err(|e| format!("Database error: {}", e))?;
        pool.close().await;

        for r in rows {
            let fn_str: String = r.try_get("first_name").unwrap_or_default();
            let mn_str: String = r.try_get("middle_name").unwrap_or_default();
            let ln_str: String = r.try_get("last_name").unwrap_or_default();
            let full_name = [fn_str, mn_str, ln_str]
                .into_iter()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            let id = r
                .try_get::<i64, _>("id")
                .or_else(|_| r.try_get::<i32, _>("id").map(|v| v as i64))
                .unwrap_or(0);
            list.push(TeacherStudentItem {
                id,
                student_code: r.try_get("student_code").unwrap_or_default(),
                full_name,
                course_id: r.try_get("course_id").ok(),
                theory_id: r.try_get("theory_id").ok(),
                practical_id: r.try_get("practical_id").ok(),
                course_name: r.try_get("course_name").unwrap_or_default(),
            });
        }
    }
    Ok(list)
}

#[tauri::command]
pub async fn teacher_get_attendance(
    db_type: String,
    db_path: String,
    date: String,
) -> Result<Vec<serde_json::Value>, String> {
    let mut list = Vec::new();
    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let rows = sqlx::query(
            "SELECT student_id, status, COALESCE(remarks, '') AS remarks
             FROM institute_attendance
             WHERE date = ?",
        )
        .bind(&date)
        .fetch_all(&pool)
        .await
        .map_err(|e| format!("Database error: {}", e))?;
        pool.close().await;
        for r in rows {
            list.push(json!({
                "student_id": r.try_get::<i64, _>("student_id").unwrap_or(0),
                "status": r.try_get::<String, _>("status").unwrap_or_else(|_| "Present".to_string()),
                "remarks": r.try_get::<String, _>("remarks").unwrap_or_default(),
            }));
        }
    } else {
        let pool = sqlx::MySqlPool::connect(&db_path)
            .await
            .map_err(|e| format!("Database connection error: {}", e))?;
        let rows = sqlx::query(
            "SELECT student_id, status, COALESCE(remarks, '') AS remarks
             FROM institute_attendance
             WHERE date = ?",
        )
        .bind(&date)
        .fetch_all(&pool)
        .await
        .map_err(|e| format!("Database error: {}", e))?;
        pool.close().await;
        for r in rows {
            let sid = r
                .try_get::<i64, _>("student_id")
                .or_else(|_| r.try_get::<i32, _>("student_id").map(|v| v as i64))
                .unwrap_or(0);
            list.push(json!({
                "student_id": sid,
                "status": r.try_get::<String, _>("status").unwrap_or_else(|_| "Present".to_string()),
                "remarks": r.try_get::<String, _>("remarks").unwrap_or_default(),
            }));
        }
    }
    Ok(list)
}

#[tauri::command]
pub async fn teacher_save_attendance(
    db_type: String,
    db_path: String,
    date: String,
    marked_by: i64,
    entries: Vec<AttendanceEntryInput>,
    sync_state: tauri::State<'_, sync_client::SharedSyncState>,
) -> Result<usize, String> {
    if entries.is_empty() {
        return Ok(0);
    }
    let mut saved = 0usize;
    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let is_paired = { sync_state.lock().await.config.paired };
        for entry in &entries {
            let res = sqlx::query(
                "INSERT INTO institute_attendance (student_id, course_id, theory_id, practical_id, date, status, remarks, marked_by, created_at, updated_at)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, datetime('now','localtime'), datetime('now','localtime'))
                 ON CONFLICT(student_id, course_id, theory_id, practical_id, date) DO UPDATE SET
                   status = excluded.status,
                   remarks = excluded.remarks,
                   marked_by = excluded.marked_by,
                   updated_at = datetime('now','localtime')",
            )
            .bind(entry.student_id)
            .bind(entry.course_id)
            .bind(entry.theory_id)
            .bind(entry.practical_id)
            .bind(&date)
            .bind(&entry.status)
            .bind(entry.remarks.as_deref().unwrap_or(""))
            .bind(marked_by)
            .execute(&pool)
            .await
            .map_err(|e| format!("Failed to save attendance: {}", e))?;
            saved += 1;

            if is_paired {
                let row_id = res.last_insert_rowid();
                let sync_uid = format!("att_{}_{}", entry.student_id, date);
                let payload = json!({
                    "id": row_id,
                    "student_id": entry.student_id,
                    "course_id": entry.course_id,
                    "theory_id": entry.theory_id,
                    "practical_id": entry.practical_id,
                    "date": date,
                    "status": entry.status,
                    "remarks": entry.remarks.as_deref().unwrap_or(""),
                    "marked_by": marked_by,
                });
                let _ = sync_client::queue_cims_outbox(
                    &pool,
                    "institute_attendance",
                    &sync_uid,
                    "upsert",
                    &payload,
                )
                .await;
            }
        }
        pool.close().await;
        if is_paired {
            let st = sync_state.inner().clone();
            tokio::spawn(async move {
                let _ = sync_client::run_sync_cycle(&st, None).await;
            });
        }
    } else {
        let pool = sqlx::MySqlPool::connect(&db_path)
            .await
            .map_err(|e| format!("Database connection error: {}", e))?;
        for entry in &entries {
            sqlx::query(
                "INSERT INTO institute_attendance (student_id, course_id, theory_id, practical_id, date, status, remarks, marked_by, updated_at)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, NOW())
                 ON DUPLICATE KEY UPDATE
                   status = VALUES(status),
                   remarks = VALUES(remarks),
                   marked_by = VALUES(marked_by),
                   updated_at = NOW()",
            )
            .bind(entry.student_id)
            .bind(entry.course_id)
            .bind(entry.theory_id)
            .bind(entry.practical_id)
            .bind(&date)
            .bind(&entry.status)
            .bind(entry.remarks.as_deref().unwrap_or(""))
            .bind(marked_by)
            .execute(&pool)
            .await
            .map_err(|e| format!("Failed to save attendance: {}", e))?;
            saved += 1;
        }
        pool.close().await;
    }
    Ok(saved)
}

#[tauri::command]
pub async fn teacher_add_payment(
    db_type: String,
    db_path: String,
    student_id: i64,
    amount: f64,
    payment_date: String,
    payment_mode: String,
    reference_no: Option<String>,
    receipt_no: Option<String>,
    remarks: Option<String>,
    created_by: Option<String>,
    sync_state: tauri::State<'_, sync_client::SharedSyncState>,
) -> Result<i64, String> {
    if amount <= 0.0 {
        return Err("Payment amount must be greater than 0.".to_string());
    }
    let mode = if payment_mode.trim().is_empty() {
        "Cash".to_string()
    } else {
        payment_mode.trim().to_string()
    };
    let cash_amount = if mode.eq_ignore_ascii_case("Cash") { amount } else { 0.0 };
    let upi_amount = if mode.eq_ignore_ascii_case("UPI") { amount } else { 0.0 };
    let ref_str = reference_no.unwrap_or_default();
    let rec_str = receipt_no.unwrap_or_default();
    let rem_str = remarks.unwrap_or_default();
    let cb_str = created_by.unwrap_or_else(|| "Teacher".to_string());

    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let res = sqlx::query(
            "INSERT INTO institute_payments (student_id, amount, payment_date, payment_mode, reference_no, receipt_no, remarks, created_by, cash_amount, upi_amount, created_at, modified_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, datetime('now','localtime'), datetime('now','localtime'))",
        )
        .bind(student_id)
        .bind(amount)
        .bind(&payment_date)
        .bind(&mode)
        .bind(&ref_str)
        .bind(&rec_str)
        .bind(&rem_str)
        .bind(&cb_str)
        .bind(cash_amount)
        .bind(upi_amount)
        .execute(&pool)
        .await
        .map_err(|e| format!("Failed to add payment: {}", e))?;

        let new_id = res.last_insert_rowid();
        let is_paired = { sync_state.lock().await.config.paired };
        if is_paired {
            let payload = json!({
                "id": new_id,
                "student_id": student_id,
                "amount": amount,
                "payment_date": payment_date,
                "payment_mode": mode,
                "reference_no": ref_str,
                "receipt_no": rec_str,
                "remarks": rem_str,
                "created_by": cb_str,
                "cash_amount": cash_amount,
                "upi_amount": upi_amount,
            });
            let _ = sync_client::queue_cims_outbox(
                &pool,
                "institute_payments",
                &format!("pay_{}_{}", student_id, new_id),
                "insert",
                &payload,
            )
            .await;
            let st = sync_state.inner().clone();
            tokio::spawn(async move {
                let _ = sync_client::run_sync_cycle(&st, None).await;
            });
        }
        pool.close().await;
        Ok(new_id)
    } else {
        let pool = sqlx::MySqlPool::connect(&db_path)
            .await
            .map_err(|e| format!("Database connection error: {}", e))?;
        let res = sqlx::query(
            "INSERT INTO institute_payments (student_id, amount, payment_date, payment_mode, reference_no, receipt_no, remarks, created_by, cash_amount, upi_amount, created_at, modified_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, NOW(), NOW())",
        )
        .bind(student_id)
        .bind(amount)
        .bind(&payment_date)
        .bind(&mode)
        .bind(&ref_str)
        .bind(&rec_str)
        .bind(&rem_str)
        .bind(&cb_str)
        .bind(cash_amount)
        .bind(upi_amount)
        .execute(&pool)
        .await
        .map_err(|e| format!("Failed to add payment: {}", e))?;
        let new_id = res.last_insert_id() as i64;
        pool.close().await;
        Ok(new_id)
    }
}

#[tauri::command]
pub async fn teacher_get_questions(
    db_type: String,
    db_path: String,
) -> Result<Vec<serde_json::Value>, String> {
    let sql = "SELECT id, question_type, COALESCE(question_language, 'english') AS question_language,
                      difficulty_level, question_text, COALESCE(question_text_secondary, '') AS question_text_secondary,
                      default_marks, COALESCE(negative_marks, 0.0) AS negative_marks
               FROM question_bank
               WHERE COALESCE(status, 1) = 1
               ORDER BY id DESC
               LIMIT 100";
    let mut list = Vec::new();
    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let rows = sqlx::query(sql)
            .fetch_all(&pool)
            .await
            .map_err(|e| format!("Database error: {}", e))?;
        pool.close().await;
        for r in rows {
            list.push(json!({
                "id": r.try_get::<i64, _>("id").unwrap_or(0),
                "question_type": r.try_get::<String, _>("question_type").unwrap_or_default(),
                "question_language": r.try_get::<String, _>("question_language").unwrap_or_default(),
                "difficulty_level": r.try_get::<String, _>("difficulty_level").unwrap_or_default(),
                "question_text": r.try_get::<String, _>("question_text").unwrap_or_default(),
                "question_text_secondary": r.try_get::<String, _>("question_text_secondary").unwrap_or_default(),
                "default_marks": r.try_get::<f64, _>("default_marks").unwrap_or(1.0),
                "negative_marks": r.try_get::<f64, _>("negative_marks").unwrap_or(0.0),
            }));
        }
    } else {
        let pool = sqlx::MySqlPool::connect(&db_path)
            .await
            .map_err(|e| format!("Database connection error: {}", e))?;
        let rows = sqlx::query(sql)
            .fetch_all(&pool)
            .await
            .map_err(|e| format!("Database error: {}", e))?;
        pool.close().await;
        for r in rows {
            let id = r
                .try_get::<i64, _>("id")
                .or_else(|_| r.try_get::<i32, _>("id").map(|v| v as i64))
                .unwrap_or(0);
            list.push(json!({
                "id": id,
                "question_type": r.try_get::<String, _>("question_type").unwrap_or_default(),
                "question_language": r.try_get::<String, _>("question_language").unwrap_or_default(),
                "difficulty_level": r.try_get::<String, _>("difficulty_level").unwrap_or_default(),
                "question_text": r.try_get::<String, _>("question_text").unwrap_or_default(),
                "question_text_secondary": r.try_get::<String, _>("question_text_secondary").unwrap_or_default(),
                "default_marks": r.try_get::<f64, _>("default_marks").unwrap_or(1.0),
                "negative_marks": r.try_get::<f64, _>("negative_marks").unwrap_or(0.0),
            }));
        }
    }
    Ok(list)
}

#[tauri::command]
pub async fn teacher_add_question(
    db_type: String,
    db_path: String,
    department_id: Option<i64>,
    course_ids: Option<Vec<i64>>,
    syllabus_ids: Option<Vec<i64>>,
    question_type: String,
    question_language: String,
    difficulty_level: String,
    question_text: String,
    question_text_secondary: Option<String>,
    default_marks: f64,
    negative_marks: f64,
    explanation: Option<String>,
    options: Vec<QuestionOptionInput>,
    sync_state: tauri::State<'_, sync_client::SharedSyncState>,
) -> Result<i64, String> {
    if question_text.trim().is_empty() {
        return Err("Question text is required.".to_string());
    }
    let needs_options = matches!(
        question_type.as_str(),
        "single_choice" | "multiple_choice" | "true_false" | "mcq"
    );
    if needs_options && options.len() < 2 {
        return Err("At least 2 options are required.".to_string());
    }
    if needs_options && !options.iter().any(|o| o.is_correct) {
        return Err("Select at least one correct option.".to_string());
    }

    let q_type = if question_type.trim().is_empty() {
        "single_choice".to_string()
    } else {
        question_type.trim().to_string()
    };
    let q_lang = if question_language.trim().is_empty() {
        "dual".to_string()
    } else {
        question_language.trim().to_string()
    };
    let diff = if difficulty_level.trim().is_empty() {
        "medium".to_string()
    } else {
        difficulty_level.trim().to_string()
    };
    let q_sec = question_text_secondary.unwrap_or_default();
    let expl = explanation.unwrap_or_default();
    let c_ids = course_ids.unwrap_or_default();
    let s_ids = syllabus_ids.unwrap_or_default();

    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let res = sqlx::query(
            "INSERT INTO question_bank (department_id, question_type, question_language, difficulty_level, question_text, question_text_secondary, default_marks, negative_marks, explanation, status, created_at, modified_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 1, datetime('now','localtime'), datetime('now','localtime'))",
        )
        .bind(department_id)
        .bind(&q_type)
        .bind(&q_lang)
        .bind(&diff)
        .bind(question_text.trim())
        .bind(if q_sec.trim().is_empty() { None } else { Some(q_sec.trim()) })
        .bind(default_marks)
        .bind(negative_marks)
        .bind(&expl)
        .execute(&pool)
        .await
        .map_err(|e| format!("Failed to add question: {}", e))?;

        let q_id = res.last_insert_rowid();
        let ts_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let q_sync_uid = format!("qb_{}_{}", ts_ms, q_id);
        let is_paired = { sync_state.lock().await.config.paired };
        if is_paired {
            let q_payload = json!({
                "id": q_id,
                "department_id": department_id,
                "question_type": q_type,
                "question_language": q_lang,
                "difficulty_level": diff,
                "question_text": question_text.trim(),
                "question_text_secondary": q_sec.trim(),
                "default_marks": default_marks,
                "negative_marks": negative_marks,
                "explanation": expl,
                "status": 1,
            });
            let _ = sync_client::queue_cims_outbox(
                &pool,
                "question_bank",
                &q_sync_uid,
                "insert",
                &q_payload,
            )
            .await;
        }

        for cid in &c_ids {
            let _ = sqlx::query("INSERT INTO question_courses (question_id, course_id) VALUES (?, ?)")
                .bind(q_id)
                .bind(cid)
                .execute(&pool)
                .await;
            if is_paired {
                let _ = sync_client::queue_cims_outbox(
                    &pool,
                    "question_courses",
                    &format!("qc_{}_{}_{}", ts_ms, q_id, cid),
                    "insert",
                    &json!({ "question_id": q_id, "question_id_uid": q_sync_uid, "course_id": cid }),
                )
                .await;
            }
        }
        for sid in &s_ids {
            let _ = sqlx::query("INSERT INTO question_syllabus (question_id, syllabus_id) VALUES (?, ?)")
                .bind(q_id)
                .bind(sid)
                .execute(&pool)
                .await;
            if is_paired {
                let _ = sync_client::queue_cims_outbox(
                    &pool,
                    "question_syllabus",
                    &format!("qs_{}_{}_{}", ts_ms, q_id, sid),
                    "insert",
                    &json!({ "question_id": q_id, "question_id_uid": q_sync_uid, "syllabus_id": sid }),
                )
                .await;
            }
        }

        for (idx, opt) in options.iter().enumerate() {
            let opt_sec = opt.option_text_secondary.as_deref().unwrap_or("").trim();
            let opt_res = sqlx::query(
                "INSERT INTO question_options (question_id, option_text, option_text_secondary, is_correct, display_order)
                 VALUES (?, ?, ?, ?, ?)",
            )
            .bind(q_id)
            .bind(opt.option_text.trim())
            .bind(if opt_sec.is_empty() { None } else { Some(opt_sec) })
            .bind(if opt.is_correct { 1 } else { 0 })
            .bind((idx + 1) as i64)
            .execute(&pool)
            .await
            .map_err(|e| format!("Failed to add question option: {}", e))?;

            if is_paired {
                let opt_id = opt_res.last_insert_rowid();
                let opt_payload = json!({
                    "id": opt_id,
                    "question_id": q_id,
                    "question_id_uid": q_sync_uid,
                    "option_text": opt.option_text.trim(),
                    "option_text_secondary": opt_sec,
                    "is_correct": if opt.is_correct { 1 } else { 0 },
                    "display_order": (idx + 1) as i64,
                });
                let _ = sync_client::queue_cims_outbox(
                    &pool,
                    "question_options",
                    &format!("qo_{}_{}_{}", ts_ms, q_id, opt_id),
                    "insert",
                    &opt_payload,
                )
                .await;
            }
        }
        pool.close().await;
        if is_paired {
            let st = sync_state.inner().clone();
            tokio::spawn(async move {
                let _ = sync_client::run_sync_cycle(&st, None).await;
            });
        }
        Ok(q_id)
    } else {
        let pool = sqlx::MySqlPool::connect(&db_path)
            .await
            .map_err(|e| format!("Database connection error: {}", e))?;
        let res = sqlx::query(
            "INSERT INTO question_bank (department_id, question_type, question_language, difficulty_level, question_text, question_text_secondary, default_marks, negative_marks, explanation, status, created_at, modified_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 1, NOW(), NOW())",
        )
        .bind(department_id)
        .bind(&q_type)
        .bind(&q_lang)
        .bind(&diff)
        .bind(question_text.trim())
        .bind(if q_sec.trim().is_empty() { None } else { Some(q_sec.trim()) })
        .bind(default_marks)
        .bind(negative_marks)
        .bind(&expl)
        .execute(&pool)
        .await
        .map_err(|e| format!("Failed to add question: {}", e))?;

        let q_id = res.last_insert_id() as i64;
        for cid in &c_ids {
            let _ = sqlx::query("INSERT INTO question_courses (question_id, course_id) VALUES (?, ?)")
                .bind(q_id)
                .bind(cid)
                .execute(&pool)
                .await;
        }
        for sid in &s_ids {
            let _ = sqlx::query("INSERT INTO question_syllabus (question_id, syllabus_id) VALUES (?, ?)")
                .bind(q_id)
                .bind(sid)
                .execute(&pool)
                .await;
        }
        for (idx, opt) in options.iter().enumerate() {
            let opt_sec = opt.option_text_secondary.as_deref().unwrap_or("").trim();
            sqlx::query(
                "INSERT INTO question_options (question_id, option_text, option_text_secondary, is_correct, display_order)
                 VALUES (?, ?, ?, ?, ?)",
            )
            .bind(q_id)
            .bind(opt.option_text.trim())
            .bind(if opt_sec.is_empty() { None } else { Some(opt_sec) })
            .bind(if opt.is_correct { 1 } else { 0 })
            .bind((idx + 1) as i64)
            .execute(&pool)
            .await
            .map_err(|e| format!("Failed to add question option: {}", e))?;
        }
        pool.close().await;
        Ok(q_id)
    }
}

#[tauri::command]
pub async fn teacher_get_question_detail(
    db_type: String,
    db_path: String,
    question_id: i64,
) -> Result<serde_json::Value, String> {
    let q_sql = "SELECT id, department_id, question_type, COALESCE(question_language, 'dual') AS question_language,
                        difficulty_level, question_text, COALESCE(question_text_secondary, '') AS question_text_secondary,
                        default_marks, COALESCE(negative_marks, 0.0) AS negative_marks, COALESCE(explanation, '') AS explanation
                 FROM question_bank WHERE id = ? LIMIT 1";
    let opt_sql = "SELECT option_text, COALESCE(option_text_secondary, '') AS option_text_secondary, is_correct
                   FROM question_options WHERE question_id = ? ORDER BY display_order ASC, id ASC";
    let c_sql = "SELECT course_id FROM question_courses WHERE question_id = ?";
    let s_sql = "SELECT syllabus_id FROM question_syllabus WHERE question_id = ?";

    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let r = sqlx::query(q_sql)
            .bind(question_id)
            .fetch_optional(&pool)
            .await
            .map_err(|e| format!("Database error: {}", e))?
            .ok_or_else(|| "Question not found".to_string())?;

        let opts: Vec<serde_json::Value> = sqlx::query(opt_sql)
            .bind(question_id)
            .fetch_all(&pool)
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|o| {
                json!({
                    "optionText": o.try_get::<String, _>("option_text").unwrap_or_default(),
                    "optionTextSecondary": o.try_get::<String, _>("option_text_secondary").unwrap_or_default(),
                    "isCorrect": o.try_get::<i64, _>("is_correct").unwrap_or(0) == 1,
                })
            })
            .collect();
        let course_ids: Vec<i64> = sqlx::query_scalar(c_sql)
            .bind(question_id)
            .fetch_all(&pool)
            .await
            .unwrap_or_default();
        let syllabus_ids: Vec<i64> = sqlx::query_scalar(s_sql)
            .bind(question_id)
            .fetch_all(&pool)
            .await
            .unwrap_or_default();
        pool.close().await;

        Ok(json!({
            "id": r.try_get::<i64, _>("id").unwrap_or(0),
            "departmentId": r.try_get::<Option<i64>, _>("department_id").ok().flatten(),
            "questionType": r.try_get::<String, _>("question_type").unwrap_or_default(),
            "questionLanguage": r.try_get::<String, _>("question_language").unwrap_or_default(),
            "difficultyLevel": r.try_get::<String, _>("difficulty_level").unwrap_or_default(),
            "questionText": r.try_get::<String, _>("question_text").unwrap_or_default(),
            "questionTextSecondary": r.try_get::<String, _>("question_text_secondary").unwrap_or_default(),
            "defaultMarks": r.try_get::<f64, _>("default_marks").unwrap_or(1.0),
            "negativeMarks": r.try_get::<f64, _>("negative_marks").unwrap_or(0.0),
            "explanation": r.try_get::<String, _>("explanation").unwrap_or_default(),
            "courseIds": course_ids,
            "syllabusIds": syllabus_ids,
            "options": opts,
        }))
    } else {
        let pool = sqlx::MySqlPool::connect(&db_path)
            .await
            .map_err(|e| format!("Database connection error: {}", e))?;
        let r = sqlx::query(q_sql)
            .bind(question_id)
            .fetch_optional(&pool)
            .await
            .map_err(|e| format!("Database error: {}", e))?
            .ok_or_else(|| "Question not found".to_string())?;

        let opts: Vec<serde_json::Value> = sqlx::query(opt_sql)
            .bind(question_id)
            .fetch_all(&pool)
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|o| {
                let ic = o
                    .try_get::<i64, _>("is_correct")
                    .or_else(|_| o.try_get::<i32, _>("is_correct").map(|v| v as i64))
                    .unwrap_or(0);
                json!({
                    "optionText": o.try_get::<String, _>("option_text").unwrap_or_default(),
                    "optionTextSecondary": o.try_get::<String, _>("option_text_secondary").unwrap_or_default(),
                    "isCorrect": ic == 1,
                })
            })
            .collect();
        let course_ids: Vec<i64> = sqlx::query_scalar(c_sql)
            .bind(question_id)
            .fetch_all(&pool)
            .await
            .unwrap_or_default();
        let syllabus_ids: Vec<i64> = sqlx::query_scalar(s_sql)
            .bind(question_id)
            .fetch_all(&pool)
            .await
            .unwrap_or_default();
        let id = r
            .try_get::<i64, _>("id")
            .or_else(|_| r.try_get::<i32, _>("id").map(|v| v as i64))
            .unwrap_or(0);
        pool.close().await;

        Ok(json!({
            "id": id,
            "departmentId": r.try_get::<Option<i64>, _>("department_id").ok().flatten(),
            "questionType": r.try_get::<String, _>("question_type").unwrap_or_default(),
            "questionLanguage": r.try_get::<String, _>("question_language").unwrap_or_default(),
            "difficultyLevel": r.try_get::<String, _>("difficulty_level").unwrap_or_default(),
            "questionText": r.try_get::<String, _>("question_text").unwrap_or_default(),
            "questionTextSecondary": r.try_get::<String, _>("question_text_secondary").unwrap_or_default(),
            "defaultMarks": r.try_get::<f64, _>("default_marks").unwrap_or(1.0),
            "negativeMarks": r.try_get::<f64, _>("negative_marks").unwrap_or(0.0),
            "explanation": r.try_get::<String, _>("explanation").unwrap_or_default(),
            "courseIds": course_ids,
            "syllabusIds": syllabus_ids,
            "options": opts,
        }))
    }
}

#[tauri::command]
pub async fn teacher_update_question(
    db_type: String,
    db_path: String,
    question_id: i64,
    department_id: Option<i64>,
    course_ids: Option<Vec<i64>>,
    syllabus_ids: Option<Vec<i64>>,
    question_type: String,
    question_language: String,
    difficulty_level: String,
    question_text: String,
    question_text_secondary: Option<String>,
    default_marks: f64,
    negative_marks: f64,
    explanation: Option<String>,
    options: Vec<QuestionOptionInput>,
) -> Result<(), String> {
    if question_text.trim().is_empty() {
        return Err("Question text is required.".to_string());
    }
    let needs_options = matches!(
        question_type.as_str(),
        "single_choice" | "multiple_choice" | "true_false" | "mcq"
    );
    if needs_options && options.len() < 2 {
        return Err("At least 2 options are required.".to_string());
    }
    if needs_options && !options.iter().any(|o| o.is_correct) {
        return Err("Select at least one correct option.".to_string());
    }

    let q_sec = question_text_secondary.unwrap_or_default();
    let expl = explanation.unwrap_or_default();
    let c_ids = course_ids.unwrap_or_default();
    let s_ids = syllabus_ids.unwrap_or_default();

    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        sqlx::query(
            "UPDATE question_bank
             SET department_id = ?, question_type = ?, question_language = ?, difficulty_level = ?,
                 question_text = ?, question_text_secondary = ?, default_marks = ?, negative_marks = ?,
                 explanation = ?, modified_at = datetime('now','localtime')
             WHERE id = ?",
        )
        .bind(department_id)
        .bind(question_type.trim())
        .bind(question_language.trim())
        .bind(difficulty_level.trim())
        .bind(question_text.trim())
        .bind(if q_sec.trim().is_empty() { None } else { Some(q_sec.trim()) })
        .bind(default_marks)
        .bind(negative_marks)
        .bind(&expl)
        .bind(question_id)
        .execute(&pool)
        .await
        .map_err(|e| format!("Failed to update question: {}", e))?;

        let _ = sqlx::query("DELETE FROM question_courses WHERE question_id = ?")
            .bind(question_id)
            .execute(&pool)
            .await;
        let _ = sqlx::query("DELETE FROM question_syllabus WHERE question_id = ?")
            .bind(question_id)
            .execute(&pool)
            .await;
        let _ = sqlx::query("DELETE FROM question_options WHERE question_id = ?")
            .bind(question_id)
            .execute(&pool)
            .await;

        for cid in &c_ids {
            let _ = sqlx::query("INSERT INTO question_courses (question_id, course_id) VALUES (?, ?)")
                .bind(question_id)
                .bind(cid)
                .execute(&pool)
                .await;
        }
        for sid in &s_ids {
            let _ = sqlx::query("INSERT INTO question_syllabus (question_id, syllabus_id) VALUES (?, ?)")
                .bind(question_id)
                .bind(sid)
                .execute(&pool)
                .await;
        }
        for (idx, opt) in options.iter().enumerate() {
            let opt_sec = opt.option_text_secondary.as_deref().unwrap_or("").trim();
            sqlx::query(
                "INSERT INTO question_options (question_id, option_text, option_text_secondary, is_correct, display_order)
                 VALUES (?, ?, ?, ?, ?)",
            )
            .bind(question_id)
            .bind(opt.option_text.trim())
            .bind(if opt_sec.is_empty() { None } else { Some(opt_sec) })
            .bind(if opt.is_correct { 1 } else { 0 })
            .bind((idx + 1) as i64)
            .execute(&pool)
            .await
            .map_err(|e| format!("Failed to update question option: {}", e))?;
        }
        pool.close().await;
    } else {
        let pool = sqlx::MySqlPool::connect(&db_path)
            .await
            .map_err(|e| format!("Database connection error: {}", e))?;
        sqlx::query(
            "UPDATE question_bank
             SET department_id = ?, question_type = ?, question_language = ?, difficulty_level = ?,
                 question_text = ?, question_text_secondary = ?, default_marks = ?, negative_marks = ?,
                 explanation = ?, modified_at = NOW()
             WHERE id = ?",
        )
        .bind(department_id)
        .bind(question_type.trim())
        .bind(question_language.trim())
        .bind(difficulty_level.trim())
        .bind(question_text.trim())
        .bind(if q_sec.trim().is_empty() { None } else { Some(q_sec.trim()) })
        .bind(default_marks)
        .bind(negative_marks)
        .bind(&expl)
        .bind(question_id)
        .execute(&pool)
        .await
        .map_err(|e| format!("Failed to update question: {}", e))?;

        let _ = sqlx::query("DELETE FROM question_courses WHERE question_id = ?")
            .bind(question_id)
            .execute(&pool)
            .await;
        let _ = sqlx::query("DELETE FROM question_syllabus WHERE question_id = ?")
            .bind(question_id)
            .execute(&pool)
            .await;
        let _ = sqlx::query("DELETE FROM question_options WHERE question_id = ?")
            .bind(question_id)
            .execute(&pool)
            .await;

        for cid in &c_ids {
            let _ = sqlx::query("INSERT INTO question_courses (question_id, course_id) VALUES (?, ?)")
                .bind(question_id)
                .bind(cid)
                .execute(&pool)
                .await;
        }
        for sid in &s_ids {
            let _ = sqlx::query("INSERT INTO question_syllabus (question_id, syllabus_id) VALUES (?, ?)")
                .bind(question_id)
                .bind(sid)
                .execute(&pool)
                .await;
        }
        for (idx, opt) in options.iter().enumerate() {
            let opt_sec = opt.option_text_secondary.as_deref().unwrap_or("").trim();
            sqlx::query(
                "INSERT INTO question_options (question_id, option_text, option_text_secondary, is_correct, display_order)
                 VALUES (?, ?, ?, ?, ?)",
            )
            .bind(question_id)
            .bind(opt.option_text.trim())
            .bind(if opt_sec.is_empty() { None } else { Some(opt_sec) })
            .bind(if opt.is_correct { 1 } else { 0 })
            .bind((idx + 1) as i64)
            .execute(&pool)
            .await
            .map_err(|e| format!("Failed to update question option: {}", e))?;
        }
        pool.close().await;
    }
    Ok(())
}

#[tauri::command]
pub async fn teacher_delete_question(
    db_type: String,
    db_path: String,
    question_id: i64,
) -> Result<(), String> {
    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        sqlx::query("UPDATE question_bank SET status = 0, modified_at = datetime('now','localtime') WHERE id = ?")
            .bind(question_id)
            .execute(&pool)
            .await
            .map_err(|e| format!("Failed to delete question: {}", e))?;
        pool.close().await;
    } else {
        let pool = sqlx::MySqlPool::connect(&db_path)
            .await
            .map_err(|e| format!("Database connection error: {}", e))?;
        sqlx::query("UPDATE question_bank SET status = 0, modified_at = NOW() WHERE id = ?")
            .bind(question_id)
            .execute(&pool)
            .await
            .map_err(|e| format!("Failed to delete question: {}", e))?;
        pool.close().await;
    }
    Ok(())
}
