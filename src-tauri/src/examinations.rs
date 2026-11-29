use serde::{Deserialize, Serialize};
use sqlx::Row;
use crate::connect_sqlite;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentExamInfo {
    pub id: i64,
    pub exam_title: String,
    pub course_id: i64,
    pub total_marks: f64,
    pub passing_marks: f64,
    pub duration_minutes: i64,
    pub instructions: Option<String>,
    pub negative_marks: Option<f64>,
    pub status: i64,
    pub attempt_status: Option<i64>, // 0 = in progress, 1 = completed, 2 = abandoned, None = not attempted
    pub attempt_score: Option<f64>,
    pub attempt_passing_status: Option<String>,
    pub attempt_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentExamQuestion {
    pub id: i64,
    pub question_type: String,
    pub question_language: String,
    pub difficulty_level: String,
    pub question_text: String,
    pub question_text_secondary: Option<String>,
    pub attachment_url: Option<String>,
    pub default_marks: f64,
    pub negative_marks: f64,
    pub marks_override: Option<f64>,
    pub question_order: i64,
    pub options: Vec<StudentQuestionOption>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentQuestionOption {
    pub id: i64,
    pub question_id: i64,
    pub option_text: String,
    pub option_text_secondary: Option<String>,
    pub display_order: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentExamAttemptDetail {
    pub id: i64,
    pub exam_title: String,
    pub total_marks: f64,
    pub passing_marks: f64,
    pub duration_minutes: i64,
    pub start_time: String,
    pub end_time: Option<String>,
    pub total_questions: i64,
    pub attempted_questions: i64,
    pub correct_answers: i64,
    pub wrong_answers: i64,
    pub score_obtained: f64,
    pub passing_status: String,
    pub status: i64,
}

#[derive(Deserialize)]
pub struct StudentResponseInput {
    pub question_id: i64,
    pub selected_option_id: Option<i64>,
}

// Helper to ensure database tables exist on the client's DB (SQLite or MySQL)
async fn ensure_exam_tables(db_type: &str, db_path: &str) -> Result<(), String> {
    if db_type == "sqlite" {
        let pool = connect_sqlite(db_path).await?;
        
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS student_exam_attempts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                student_id INTEGER NOT NULL,
                exam_id INTEGER NOT NULL,
                start_time TEXT NOT NULL,
                end_time TEXT,
                total_questions INTEGER DEFAULT 0,
                attempted_questions INTEGER DEFAULT 0,
                correct_answers INTEGER DEFAULT 0,
                wrong_answers INTEGER DEFAULT 0,
                score_obtained REAL DEFAULT 0.0,
                passing_status TEXT DEFAULT 'fail',
                status INTEGER DEFAULT 0,
                created_at TEXT,
                modified_at TEXT
            )"
        )
        .execute(&pool)
        .await
        .map_err(|e| format!("Failed to create SQLite student_exam_attempts: {}", e))?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS student_exam_responses (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                attempt_id INTEGER NOT NULL,
                question_id INTEGER NOT NULL,
                selected_option_id INTEGER,
                is_correct INTEGER DEFAULT 0,
                marks_obtained REAL DEFAULT 0.0,
                FOREIGN KEY(attempt_id) REFERENCES student_exam_attempts(id) ON DELETE CASCADE
            )"
        )
        .execute(&pool)
        .await
        .map_err(|e| format!("Failed to create SQLite student_exam_responses: {}", e))?;

        pool.close().await;
    } else {
        let pool = sqlx::MySqlPool::connect(db_path)
            .await
            .map_err(|e| format!("MySQL connection failed: {}", e))?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS student_exam_attempts (
                id BIGINT AUTO_INCREMENT PRIMARY KEY,
                student_id BIGINT NOT NULL,
                exam_id BIGINT NOT NULL,
                start_time DATETIME NOT NULL,
                end_time DATETIME NULL,
                total_questions BIGINT DEFAULT 0,
                attempted_questions BIGINT DEFAULT 0,
                correct_answers BIGINT DEFAULT 0,
                wrong_answers BIGINT DEFAULT 0,
                score_obtained DOUBLE DEFAULT 0.0,
                passing_status VARCHAR(20) DEFAULT 'fail',
                status BIGINT DEFAULT 0,
                created_at DATETIME NULL,
                modified_at DATETIME NULL
            )"
        )
        .execute(&pool)
        .await
        .map_err(|e| format!("Failed to create MySQL student_exam_attempts: {}", e))?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS student_exam_responses (
                id BIGINT AUTO_INCREMENT PRIMARY KEY,
                attempt_id BIGINT NOT NULL,
                question_id BIGINT NOT NULL,
                selected_option_id BIGINT NULL,
                is_correct BIGINT DEFAULT 0,
                marks_obtained DOUBLE DEFAULT 0.0,
                FOREIGN KEY(attempt_id) REFERENCES student_exam_attempts(id) ON DELETE CASCADE
            )"
        )
        .execute(&pool)
        .await
        .map_err(|e| format!("Failed to create MySQL student_exam_responses: {}", e))?;

        pool.close().await;
    }
    Ok(())
}

#[tauri::command]
pub async fn get_student_exams(
    db_type: String,
    db_path: String,
    student_id: i64,
) -> Result<Vec<StudentExamInfo>, String> {
    ensure_exam_tables(&db_type, &db_path).await?;

    let sql = "
        SELECT DISTINCT 
            e.id, 
            e.exam_title, 
            e.course_id, 
            e.total_marks, 
            e.passing_marks, 
            e.duration_minutes, 
            e.instructions, 
            e.negative_marks, 
            e.status,
            att.status as attempt_status,
            att.score_obtained as attempt_score,
            att.passing_status as attempt_passing_status,
            att.id as attempt_id
        FROM institute_exams e
        JOIN exam_assignments a ON e.id = a.exam_id
        LEFT JOIN institute_academics ac ON ac.student_id = ?
        LEFT JOIN student_exam_attempts att ON e.id = att.exam_id AND att.student_id = ?
        WHERE e.status = 1 AND (
            a.student_id = ? OR
            (a.course_id IS NOT NULL AND a.course_id = ac.course_id) OR
            (a.theory_id IS NOT NULL AND a.theory_id = ac.theory_id) OR
            (a.practical_id IS NOT NULL AND a.practical_id = ac.practical_id)
        )
        ORDER BY e.id DESC
    ";

    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let rows = sqlx::query(sql)
            .bind(student_id)
            .bind(student_id)
            .bind(student_id)
            .fetch_all(&pool)
            .await
            .map_err(|e| format!("SQLite query failed: {}", e))?;
        pool.close().await;

        let exams = rows.into_iter().map(|r| StudentExamInfo {
            id: r.get("id"),
            exam_title: r.get("exam_title"),
            course_id: r.get("course_id"),
            total_marks: r.get("total_marks"),
            passing_marks: r.get("passing_marks"),
            duration_minutes: r.get("duration_minutes"),
            instructions: r.get("instructions"),
            negative_marks: r.get("negative_marks"),
            status: r.get("status"),
            attempt_status: r.get("attempt_status"),
            attempt_score: r.get("attempt_score"),
            attempt_passing_status: r.get("attempt_passing_status"),
            attempt_id: r.get("attempt_id"),
        }).collect();

        Ok(exams)
    } else {
        let pool = sqlx::MySqlPool::connect(&db_path)
            .await
            .map_err(|e| format!("MySQL connection failed: {}", e))?;
        let rows = sqlx::query(sql)
            .bind(student_id)
            .bind(student_id)
            .bind(student_id)
            .fetch_all(&pool)
            .await
            .map_err(|e| format!("MySQL query failed: {}", e))?;
        pool.close().await;

        let exams = rows.into_iter().map(|r| {
            let attempt_status: Option<i64> = r.try_get::<Option<i64>, _>("attempt_status")
                .or_else(|_| r.try_get::<Option<i32>, _>("attempt_status").map(|v| v.map(|x| x as i64)))
                .ok().flatten();
            let attempt_id: Option<i64> = r.try_get::<Option<i64>, _>("attempt_id")
                .or_else(|_| r.try_get::<Option<i32>, _>("attempt_id").map(|v| v.map(|x| x as i64)))
                .ok().flatten();


            StudentExamInfo {
                id: r.get("id"),
                exam_title: r.get("exam_title"),
                course_id: r.get("course_id"),
                total_marks: r.get("total_marks"),
                passing_marks: r.get("passing_marks"),
                duration_minutes: r.get("duration_minutes"),
                instructions: r.get("instructions"),
                negative_marks: r.get("negative_marks"),
                status: r.get("status"),
                attempt_status,
                attempt_score: r.get("attempt_score"),
                attempt_passing_status: r.get("attempt_passing_status"),
                attempt_id,
            }
        }).collect();

        Ok(exams)
    }
}

#[tauri::command]
pub async fn get_exam_questions_for_student(
    db_type: String,
    db_path: String,
    exam_id: i64,
) -> Result<Vec<StudentExamQuestion>, String> {
    ensure_exam_tables(&db_type, &db_path).await?;

    let q_sql = "
        SELECT 
            q.id, 
            q.question_type, 
            q.question_language, 
            q.difficulty_level, 
            q.question_text, 
            q.question_text_secondary, 
            q.attachment_url, 
            q.default_marks, 
            q.negative_marks,
            eq.marks_override,
            eq.question_order
        FROM exam_questions eq
        JOIN question_bank q ON eq.question_id = q.id
        WHERE eq.exam_id = ?
        ORDER BY eq.question_order ASC
    ";

    let opt_sql = "
        SELECT id, question_id, option_text, option_text_secondary, display_order
        FROM question_options
        WHERE question_id = ?
        ORDER BY display_order ASC, id ASC
    ";

    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let q_rows = sqlx::query(q_sql)
            .bind(exam_id)
            .fetch_all(&pool)
            .await
            .map_err(|e| format!("SQLite query failed: {}", e))?;

        let mut questions = Vec::new();
        for qr in q_rows {
            let question_id: i64 = qr.get("id");
            let opt_rows = sqlx::query(opt_sql)
                .bind(question_id)
                .fetch_all(&pool)
                .await
                .map_err(|e| format!("SQLite options query failed: {}", e))?;

            let options = opt_rows.into_iter().map(|or| StudentQuestionOption {
                id: or.get("id"),
                question_id: or.get("question_id"),
                option_text: or.get("option_text"),
                option_text_secondary: or.get("option_text_secondary"),
                display_order: or.get("display_order"),
            }).collect();

            questions.push(StudentExamQuestion {
                id: question_id,
                question_type: qr.get("question_type"),
                question_language: qr.get("question_language"),
                difficulty_level: qr.get("difficulty_level"),
                question_text: qr.get("question_text"),
                question_text_secondary: qr.get("question_text_secondary"),
                attachment_url: qr.get("attachment_url"),
                default_marks: qr.get("default_marks"),
                negative_marks: qr.get("negative_marks"),
                marks_override: qr.get("marks_override"),
                question_order: qr.get("question_order"),
                options,
            });
        }
        pool.close().await;
        Ok(questions)
    } else {
        let pool = sqlx::MySqlPool::connect(&db_path)
            .await
            .map_err(|e| format!("MySQL connection failed: {}", e))?;
        let q_rows = sqlx::query(q_sql)
            .bind(exam_id)
            .fetch_all(&pool)
            .await
            .map_err(|e| format!("MySQL query failed: {}", e))?;

        let mut questions = Vec::new();
        for qr in q_rows {
            let question_id: i64 = qr.get("id");
            let opt_rows = sqlx::query(opt_sql)
                .bind(question_id)
                .fetch_all(&pool)
                .await
                .map_err(|e| format!("MySQL options query failed: {}", e))?;

            let options = opt_rows.into_iter().map(|or| StudentQuestionOption {
                id: or.get("id"),
                question_id: or.get("question_id"),
                option_text: or.get("option_text"),
                option_text_secondary: or.get("option_text_secondary"),
                display_order: or.get("display_order"),
            }).collect();

            let question_order: i64 = qr.try_get::<i64, _>("question_order")
                .or_else(|_| qr.try_get::<i32, _>("question_order").map(|v| v as i64))
                .unwrap_or(0);

            questions.push(StudentExamQuestion {
                id: question_id,
                question_type: qr.get("question_type"),
                question_language: qr.get("question_language"),
                difficulty_level: qr.get("difficulty_level"),
                question_text: qr.get("question_text"),
                question_text_secondary: qr.get("question_text_secondary"),
                attachment_url: qr.get("attachment_url"),
                default_marks: qr.get("default_marks"),
                negative_marks: qr.get("negative_marks"),
                marks_override: qr.get("marks_override"),
                question_order,
                options,
            });
        }
        pool.close().await;
        Ok(questions)
    }
}

#[tauri::command]
pub async fn start_exam_attempt(
    db_type: String,
    db_path: String,
    student_id: i64,
    exam_id: i64,
) -> Result<i64, String> {
    ensure_exam_tables(&db_type, &db_path).await?;

    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        
        // Check if there is an active in-progress attempt already, return it if exists
        let existing: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM student_exam_attempts WHERE student_id = ? AND exam_id = ? AND status = 0 LIMIT 1"
        )
        .bind(student_id)
        .bind(exam_id)
        .fetch_optional(&pool)
        .await
        .unwrap_or_default();

        if let Some(id) = existing {
            pool.close().await;
            return Ok(id);
        }

        // Check if completed attempt exists - block re-attempt
        let completed: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM student_exam_attempts WHERE student_id = ? AND exam_id = ? AND status = 1 LIMIT 1"
        )
        .bind(student_id)
        .bind(exam_id)
        .fetch_optional(&pool)
        .await
        .unwrap_or_default();

        if completed.is_some() {
            pool.close().await;
            return Err("You have already completed this examination.".to_string());
        }

        let res = sqlx::query(
            "INSERT INTO student_exam_attempts (student_id, exam_id, start_time, status, created_at, modified_at)
             VALUES (?, ?, datetime('now'), 0, datetime('now'), datetime('now'))"
        )
        .bind(student_id)
        .bind(exam_id)
        .execute(&pool)
        .await
        .map_err(|e| format!("SQLite start attempt failed: {}", e))?;

        let id = res.last_insert_rowid();
        pool.close().await;
        Ok(id)
    } else {
        let pool = sqlx::MySqlPool::connect(&db_path)
            .await
            .map_err(|e| format!("MySQL connection failed: {}", e))?;
            
        let existing: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM student_exam_attempts WHERE student_id = ? AND exam_id = ? AND status = 0 LIMIT 1"
        )
        .bind(student_id)
        .bind(exam_id)
        .fetch_optional(&pool)
        .await
        .unwrap_or_default();

        if let Some(id) = existing {
            pool.close().await;
            return Ok(id);
        }

        let completed: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM student_exam_attempts WHERE student_id = ? AND exam_id = ? AND status = 1 LIMIT 1"
        )
        .bind(student_id)
        .bind(exam_id)
        .fetch_optional(&pool)
        .await
        .unwrap_or_default();

        if completed.is_some() {
            pool.close().await;
            return Err("You have already completed this examination.".to_string());
        }

        let res = sqlx::query(
            "INSERT INTO student_exam_attempts (student_id, exam_id, start_time, status, created_at, modified_at)
             VALUES (?, ?, NOW(), 0, NOW(), NOW())"
        )
        .bind(student_id)
        .bind(exam_id)
        .execute(&pool)
        .await
        .map_err(|e| format!("MySQL start attempt failed: {}", e))?;

        let id = res.last_insert_id() as i64;
        pool.close().await;
        Ok(id)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitResultSummary {
    pub attempt_id: i64,
    pub total_questions: i64,
    pub attempted_questions: i64,
    pub correct_answers: i64,
    pub wrong_answers: i64,
    pub score_obtained: f64,
    pub passing_status: String,
    pub status: i64,
}

#[tauri::command]
pub async fn submit_exam_attempt(
    db_type: String,
    db_path: String,
    attempt_id: i64,
    responses: Vec<StudentResponseInput>,
) -> Result<SubmitResultSummary, String> {
    ensure_exam_tables(&db_type, &db_path).await?;

    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let mut tx = pool.begin().await.map_err(|e| e.to_string())?;

        // 1. Fetch exam info & correct options
        let (exam_id, _student_id): (i64, i64) = sqlx::query_as(
            "SELECT exam_id, student_id FROM student_exam_attempts WHERE id = ?"
        )
        .bind(attempt_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| format!("Failed to fetch attempt record: {}", e))?;

        let (passing_marks, exam_negative_marks): (f64, Option<f64>) = sqlx::query_as(
            "SELECT passing_marks, negative_marks FROM institute_exams WHERE id = ?"
        )
        .bind(exam_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| format!("Failed to fetch exam record: {}", e))?;

        // 2. Fetch exam questions with marks
        let q_rows = sqlx::query(
            "SELECT eq.question_id, eq.marks_override, q.default_marks, q.negative_marks as q_negative
             FROM exam_questions eq
             JOIN question_bank q ON eq.question_id = q.id
             WHERE eq.exam_id = ?"
        )
        .bind(exam_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(|e| format!("Failed to fetch exam questions: {}", e))?;

        // Clear any previous responses for this attempt
        sqlx::query("DELETE FROM student_exam_responses WHERE attempt_id = ?")
            .bind(attempt_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Failed to clean previous responses: {}", e))?;

        let total_questions = q_rows.len() as i64;
        let mut attempted_questions = 0;
        let mut correct_answers = 0;
        let mut wrong_answers = 0;
        let mut score_obtained = 0.0;

        for qr in q_rows {
            let question_id: i64 = qr.get("question_id");
            let q_marks: f64 = qr.get::<Option<f64>, _>("marks_override").unwrap_or_else(|| qr.get("default_marks"));
            let q_neg: f64 = exam_negative_marks.unwrap_or_else(|| qr.get("q_negative"));

            let user_resp = responses.iter().find(|r| r.question_id == question_id);
            let selected_opt = user_resp.and_then(|r| r.selected_option_id);

            let mut is_correct = 0;
            let mut marks_obtained = 0.0;

            if let Some(opt_id) = selected_opt {
                attempted_questions += 1;
                // Verify correctness
                let db_is_correct: i64 = sqlx::query_scalar(
                    "SELECT is_correct FROM question_options WHERE id = ? AND question_id = ?"
                )
                .bind(opt_id)
                .bind(question_id)
                .fetch_one(&mut *tx)
                .await
                .unwrap_or(0);

                if db_is_correct == 1 {
                    correct_answers += 1;
                    is_correct = 1;
                    marks_obtained = q_marks;
                } else {
                    wrong_answers += 1;
                    marks_obtained = -q_neg;
                }
            }

            score_obtained += marks_obtained;

            sqlx::query(
                "INSERT INTO student_exam_responses (attempt_id, question_id, selected_option_id, is_correct, marks_obtained)
                 VALUES (?, ?, ?, ?, ?)"
            )
            .bind(attempt_id)
            .bind(question_id)
            .bind(selected_opt)
            .bind(is_correct)
            .bind(marks_obtained)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Failed to save student response: {}", e))?;
        }

        // Cap score at 0.0 if it went negative (or keep negative depending on system)
        if score_obtained < 0.0 {
            score_obtained = 0.0;
        }

        let passing_status = if score_obtained >= passing_marks { "pass" } else { "fail" };

        sqlx::query(
            "UPDATE student_exam_attempts 
             SET end_time = datetime('now'), 
                 total_questions = ?, 
                 attempted_questions = ?, 
                 correct_answers = ?, 
                 wrong_answers = ?, 
                 score_obtained = ?, 
                 passing_status = ?, 
                 status = 1, 
                 modified_at = datetime('now')
             WHERE id = ?"
        )
        .bind(total_questions)
        .bind(attempted_questions)
        .bind(correct_answers)
        .bind(wrong_answers)
        .bind(score_obtained)
        .bind(passing_status)
        .bind(attempt_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Failed to update attempt summary: {}", e))?;

        tx.commit().await.map_err(|e| e.to_string())?;
        pool.close().await;

        Ok(SubmitResultSummary {
            attempt_id,
            total_questions,
            attempted_questions,
            correct_answers,
            wrong_answers,
            score_obtained,
            passing_status: passing_status.to_string(),
            status: 1,
        })
    } else {
        let pool = sqlx::MySqlPool::connect(&db_path)
            .await
            .map_err(|e| format!("MySQL connection failed: {}", e))?;
        let mut tx = pool.begin().await.map_err(|e| e.to_string())?;

        let (exam_id, _student_id): (i64, i64) = sqlx::query_as(
            "SELECT exam_id, student_id FROM student_exam_attempts WHERE id = ?"
        )
        .bind(attempt_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| format!("Failed to fetch attempt record: {}", e))?;

        let (passing_marks, exam_negative_marks): (f64, Option<f64>) = sqlx::query_as(
            "SELECT passing_marks, negative_marks FROM institute_exams WHERE id = ?"
        )
        .bind(exam_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| format!("Failed to fetch exam record: {}", e))?;

        let q_rows = sqlx::query(
            "SELECT eq.question_id, eq.marks_override, q.default_marks, q.negative_marks as q_negative
             FROM exam_questions eq
             JOIN question_bank q ON eq.question_id = q.id
             WHERE eq.exam_id = ?"
        )
        .bind(exam_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(|e| format!("Failed to fetch exam questions: {}", e))?;

        sqlx::query("DELETE FROM student_exam_responses WHERE attempt_id = ?")
            .bind(attempt_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Failed to clean previous responses: {}", e))?;

        let total_questions = q_rows.len() as i64;
        let mut attempted_questions = 0;
        let mut correct_answers = 0;
        let mut wrong_answers = 0;
        let mut score_obtained = 0.0;

        for qr in q_rows {
            let question_id: i64 = qr.get("question_id");
            let q_marks: f64 = qr.get::<Option<f64>, _>("marks_override").unwrap_or_else(|| qr.get("default_marks"));
            let q_neg: f64 = exam_negative_marks.unwrap_or_else(|| qr.get("q_negative"));

            let user_resp = responses.iter().find(|r| r.question_id == question_id);
            let selected_opt = user_resp.and_then(|r| r.selected_option_id);

            let mut is_correct = 0;
            let mut marks_obtained = 0.0;

            if let Some(opt_id) = selected_opt {
                attempted_questions += 1;
                let db_is_correct: i64 = sqlx::query_scalar(
                    "SELECT is_correct FROM question_options WHERE id = ? AND question_id = ?"
                )
                .bind(opt_id)
                .bind(question_id)
                .fetch_one(&mut *tx)
                .await
                .unwrap_or(0);

                if db_is_correct == 1 {
                    correct_answers += 1;
                    is_correct = 1;
                    marks_obtained = q_marks;
                } else {
                    wrong_answers += 1;
                    marks_obtained = -q_neg;
                }
            }

            score_obtained += marks_obtained;

            sqlx::query(
                "INSERT INTO student_exam_responses (attempt_id, question_id, selected_option_id, is_correct, marks_obtained)
                 VALUES (?, ?, ?, ?, ?)"
            )
            .bind(attempt_id)
            .bind(question_id)
            .bind(selected_opt)
            .bind(is_correct)
            .bind(marks_obtained)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("Failed to save student response: {}", e))?;
        }

        if score_obtained < 0.0 {
            score_obtained = 0.0;
        }

        let passing_status = if score_obtained >= passing_marks { "pass" } else { "fail" };

        sqlx::query(
            "UPDATE student_exam_attempts 
             SET end_time = NOW(), 
                 total_questions = ?, 
                 attempted_questions = ?, 
                 correct_answers = ?, 
                 wrong_answers = ?, 
                 score_obtained = ?, 
                 passing_status = ?, 
                 status = 1, 
                 modified_at = NOW()
             WHERE id = ?"
        )
        .bind(total_questions)
        .bind(attempted_questions)
        .bind(correct_answers)
        .bind(wrong_answers)
        .bind(score_obtained)
        .bind(passing_status)
        .bind(attempt_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Failed to update attempt summary: {}", e))?;

        tx.commit().await.map_err(|e| e.to_string())?;
        pool.close().await;

        Ok(SubmitResultSummary {
            attempt_id,
            total_questions,
            attempted_questions,
            correct_answers,
            wrong_answers,
            score_obtained,
            passing_status: passing_status.to_string(),
            status: 1,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradedResponseDetail {
    pub question_id: i64,
    pub question_text: String,
    pub question_text_secondary: Option<String>,
    pub explanation: Option<String>,
    pub default_marks: f64,
    pub negative_marks: f64,
    pub marks_override: Option<f64>,
    pub marks_obtained: f64,
    pub is_correct: i64,
    pub selected_option_id: Option<i64>,
    pub options: Vec<GradedOptionDetail>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradedOptionDetail {
    pub id: i64,
    pub option_text: String,
    pub option_text_secondary: Option<String>,
    pub is_correct: i64,
}

#[tauri::command]
pub async fn get_student_exam_attempts(
    db_type: String,
    db_path: String,
    student_id: i64,
) -> Result<Vec<StudentExamAttemptDetail>, String> {
    ensure_exam_tables(&db_type, &db_path).await?;

    let sql = "
        SELECT 
            att.id,
            e.exam_title,
            e.total_marks,
            e.passing_marks,
            e.duration_minutes,
            att.start_time,
            att.end_time,
            att.total_questions,
            att.attempted_questions,
            att.correct_answers,
            att.wrong_answers,
            att.score_obtained,
            att.passing_status,
            att.status
        FROM student_exam_attempts att
        JOIN institute_exams e ON att.exam_id = e.id
        WHERE att.student_id = ? AND att.status = 1
        ORDER BY att.id DESC
    ";

    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let rows = sqlx::query(sql)
            .bind(student_id)
            .fetch_all(&pool)
            .await
            .map_err(|e| format!("SQLite query failed: {}", e))?;
        pool.close().await;

        let list = rows.into_iter().map(|r| StudentExamAttemptDetail {
            id: r.get("id"),
            exam_title: r.get("exam_title"),
            total_marks: r.get("total_marks"),
            passing_marks: r.get("passing_marks"),
            duration_minutes: r.get("duration_minutes"),
            start_time: r.get("start_time"),
            end_time: r.get("end_time"),
            total_questions: r.get("total_questions"),
            attempted_questions: r.get("attempted_questions"),
            correct_answers: r.get("correct_answers"),
            wrong_answers: r.get("wrong_answers"),
            score_obtained: r.get("score_obtained"),
            passing_status: r.get("passing_status"),
            status: r.get("status"),
        }).collect();

        Ok(list)
    } else {
        let pool = sqlx::MySqlPool::connect(&db_path)
            .await
            .map_err(|e| format!("MySQL connection failed: {}", e))?;
        let sql_mysql = "
            SELECT 
                att.id,
                e.exam_title,
                e.total_marks,
                e.passing_marks,
                e.duration_minutes,
                CAST(att.start_time AS CHAR) as start_time,
                CAST(att.end_time AS CHAR) as end_time,
                att.total_questions,
                att.attempted_questions,
                att.correct_answers,
                att.wrong_answers,
                att.score_obtained,
                att.passing_status,
                att.status
            FROM student_exam_attempts att
            JOIN institute_exams e ON att.exam_id = e.id
            WHERE att.student_id = ? AND att.status = 1
            ORDER BY att.id DESC
        ";
        let rows = sqlx::query(sql_mysql)
            .bind(student_id)
            .fetch_all(&pool)
            .await
            .map_err(|e| format!("MySQL query failed: {}", e))?;
        pool.close().await;

        let list = rows.into_iter().map(|r| {
            let id: i64 = r.try_get::<i64, _>("id").or_else(|_| r.try_get::<i32, _>("id").map(|v| v as i64)).unwrap_or(0);
            let duration_minutes: i64 = r.try_get::<i64, _>("duration_minutes").or_else(|_| r.try_get::<i32, _>("duration_minutes").map(|v| v as i64)).unwrap_or(0);
            let total_questions: i64 = r.try_get::<i64, _>("total_questions").or_else(|_| r.try_get::<i32, _>("total_questions").map(|v| v as i64)).unwrap_or(0);
            let attempted_questions: i64 = r.try_get::<i64, _>("attempted_questions").or_else(|_| r.try_get::<i32, _>("attempted_questions").map(|v| v as i64)).unwrap_or(0);
            let correct_answers: i64 = r.try_get::<i64, _>("correct_answers").or_else(|_| r.try_get::<i32, _>("correct_answers").map(|v| v as i64)).unwrap_or(0);
            let wrong_answers: i64 = r.try_get::<i64, _>("wrong_answers").or_else(|_| r.try_get::<i32, _>("wrong_answers").map(|v| v as i64)).unwrap_or(0);
            let status: i64 = r.try_get::<i64, _>("status").or_else(|_| r.try_get::<i32, _>("status").map(|v| v as i64)).unwrap_or(0);

            StudentExamAttemptDetail {
                id,
                exam_title: r.get("exam_title"),
                total_marks: r.get("total_marks"),
                passing_marks: r.get("passing_marks"),
                duration_minutes,
                start_time: r.get("start_time"),
                end_time: r.get("end_time"),
                total_questions,
                attempted_questions,
                correct_answers,
                wrong_answers,
                score_obtained: r.get("score_obtained"),
                passing_status: r.get("passing_status"),
                status,
            }
        }).collect();

        Ok(list)
    }
}

#[tauri::command]
pub async fn get_graded_exam_results(
    db_type: String,
    db_path: String,
    attempt_id: i64,
) -> Result<Vec<GradedResponseDetail>, String> {
    ensure_exam_tables(&db_type, &db_path).await?;

    let main_sql = "
        SELECT 
            er.question_id,
            q.question_text,
            q.question_text_secondary,
            q.explanation,
            q.default_marks,
            q.negative_marks,
            eq.marks_override,
            er.marks_obtained,
            er.is_correct,
            er.selected_option_id
        FROM student_exam_responses er
        JOIN student_exam_attempts att ON er.attempt_id = att.id
        JOIN exam_questions eq ON att.exam_id = eq.exam_id AND er.question_id = eq.question_id
        JOIN question_bank q ON er.question_id = q.id
        WHERE er.attempt_id = ?
        ORDER BY eq.question_order ASC
    ";

    let opt_sql = "
        SELECT id, option_text, option_text_secondary, is_correct
        FROM question_options
        WHERE question_id = ?
        ORDER BY display_order ASC, id ASC
    ";

    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let rows = sqlx::query(main_sql)
            .bind(attempt_id)
            .fetch_all(&pool)
            .await
            .map_err(|e| format!("SQLite graded results query failed: {}", e))?;

        let mut results = Vec::new();
        for r in rows {
            let question_id: i64 = r.get("question_id");
            let opt_rows = sqlx::query(opt_sql)
                .bind(question_id)
                .fetch_all(&pool)
                .await
                .map_err(|e| format!("SQLite graded options query failed: {}", e))?;

            let options = opt_rows.into_iter().map(|or| GradedOptionDetail {
                id: or.get("id"),
                option_text: or.get("option_text"),
                option_text_secondary: or.get("option_text_secondary"),
                is_correct: or.get("is_correct"),
            }).collect();

            results.push(GradedResponseDetail {
                question_id,
                question_text: r.get("question_text"),
                question_text_secondary: r.get("question_text_secondary"),
                explanation: r.get("explanation"),
                default_marks: r.get("default_marks"),
                negative_marks: r.get("negative_marks"),
                marks_override: r.get("marks_override"),
                marks_obtained: r.get("marks_obtained"),
                is_correct: r.get("is_correct"),
                selected_option_id: r.get("selected_option_id"),
                options,
            });
        }
        pool.close().await;
        Ok(results)
    } else {
        let pool = sqlx::MySqlPool::connect(&db_path)
            .await
            .map_err(|e| format!("MySQL connection failed: {}", e))?;
        let rows = sqlx::query(main_sql)
            .bind(attempt_id)
            .fetch_all(&pool)
            .await
            .map_err(|e| format!("MySQL graded results query failed: {}", e))?;

        let mut results = Vec::new();
        for r in rows {
            let question_id: i64 = r.get("question_id");
            let opt_rows = sqlx::query(opt_sql)
                .bind(question_id)
                .fetch_all(&pool)
                .await
                .map_err(|e| format!("MySQL graded options query failed: {}", e))?;

            let options = opt_rows.into_iter().map(|or| GradedOptionDetail {
                id: or.get("id"),
                option_text: or.get("option_text"),
                option_text_secondary: or.get("option_text_secondary"),
                is_correct: or.get("is_correct"),
            }).collect();

            let is_correct: i64 = r.try_get::<i64, _>("is_correct")
                .or_else(|_| r.try_get::<i32, _>("is_correct").map(|v| v as i64))
                .unwrap_or(0);
            let selected_option_id: Option<i64> = r.try_get::<Option<i64>, _>("selected_option_id")
                .or_else(|_| r.try_get::<Option<i32>, _>("selected_option_id").map(|v| v.map(|x| x as i64)))
                .ok().flatten();


            results.push(GradedResponseDetail {
                question_id,
                question_text: r.get("question_text"),
                question_text_secondary: r.get("question_text_secondary"),
                explanation: r.get("explanation"),
                default_marks: r.get("default_marks"),
                negative_marks: r.get("negative_marks"),
                marks_override: r.get("marks_override"),
                marks_obtained: r.get("marks_obtained"),
                is_correct,
                selected_option_id,
                options,
            });
        }
        pool.close().await;
        Ok(results)
    }
}
