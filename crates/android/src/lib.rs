//! # lib.rs (Android JNI Bridge)
//!
//! Jembatan antara Kotlin UI dan logika Rust (tasktrack_core).
//! Semua fungsi diekspor dengan nama `Java_com_tasktrack_mvp_TaskTrackNative_native*`
//! dan dipanggil dari `NativeBridge.kt`.
//!
//! State global `AppState` menyimpan semua repository dan diinisialisasi sekali
//! melalui `OnceLock<Mutex<AppState>>`.

use jni::JNIEnv;
use jni::objects::{JClass, JObject, JString};
use std::sync::{Mutex, OnceLock};

use tasktrack_core::{
    ai::MockAIEngine,
    attendance::{check_in, check_out},
    models::{AttendanceMethod, Role, Task, TaskPriority, User},
    repository::{InMemoryRepository, Repository, TaskRepository},
    sync::OfflineSyncEngine,
};
use tasktrack_core::models::{
    Attendance, Schedule, Team, TaskAssignment,
};

// ---------------------------------------------------------------------------
// State global aplikasi
// ---------------------------------------------------------------------------

struct AppState {
    users: InMemoryRepository<User>,
    tasks: InMemoryRepository<Task>,
    teams: InMemoryRepository<Team>,
    attendance: InMemoryRepository<Attendance>,
    schedules: InMemoryRepository<Schedule>,
    assignments: InMemoryRepository<TaskAssignment>,
    ai: MockAIEngine,
    sync: OfflineSyncEngine,
}

impl Default for AppState {
    fn default() -> Self {
        let mut users = InMemoryRepository::<User>::new();
        let andi = User::new("Andi Wijaya".into(), "andi@tasktrack.id".into(), Role::Manager);
        let budi = User::new("Budi Santoso".into(), "budi@tasktrack.id".into(), Role::Member);
        let _ = users.create(andi.clone());
        let _ = users.create(budi.clone());

        let mut teams = InMemoryRepository::<Team>::new();
        let team = Team::new("Tim Pengembang".into(), andi.id.clone());
        let _ = teams.create(team);

        Self {
            users,
            tasks: InMemoryRepository::new(),
            teams,
            attendance: InMemoryRepository::new(),
            schedules: InMemoryRepository::new(),
            assignments: InMemoryRepository::new(),
            ai: MockAIEngine,
            sync: OfflineSyncEngine,
        }
    }
}

static APP_STATE: OnceLock<Mutex<AppState>> = OnceLock::new();

fn state() -> &'static Mutex<AppState> {
    APP_STATE.get_or_init(|| Mutex::new(AppState::default()))
}

// ---------------------------------------------------------------------------
// Fungsi pembantu JNI
// ---------------------------------------------------------------------------

fn jstring_to_string(env: &JNIEnv, s: JString) -> String {
    env.get_string(s)
        .map(|s| s.as_str().to_owned())
        .unwrap_or_default()
}

fn to_jstring(env: &JNIEnv, s: &str) -> JObject {
    env.new_string(s)
        .map(|s| s.into_inner())
        .unwrap_or_else(|_| JObject::null())
}

fn json<T: serde::Serialize>(env: &JNIEnv, value: &T) -> JObject {
    serde_json::to_string(value)
        .ok()
        .map(|s| to_jstring(env, &s))
        .unwrap_or_else(|| JObject::null())
}


#[no_mangle]
pub extern "system" fn Java_com_tasktrack_mvp_TaskTrackNative_nativeListAttendance(
    mut env: JNIEnv,
    _class: JClass,
    user_id: JString,
) -> JObject {
    let user_id = jstring_to_string(&env, user_id);
    let st = state().lock().unwrap();
    let atts: Vec<Attendance> = st.attendance.list()
        .into_iter()
        .filter(|a| a.user_id == user_id)
        .collect();
    drop(st);
    json(&env, &atts)
}

#[no_mangle]
pub extern "system" fn Java_com_tasktrack_mvp_TaskTrackNative_nativeSuggestPriority(
    mut env: JNIEnv,
    _class: JClass,
    task_json: JString,
) -> JObject {
    let task_json = jstring_to_string(&env, task_json);
    let task: Task = match serde_json::from_str(&task_json) {
        Ok(t) => t,
        Err(_) => return to_jstring(&env, &serde_json::json!({"error": "invalid task json"})),
    };
    let prio = state().lock().unwrap().ai.suggest_task_priority(&task);
    to_jstring(&env, &format!("{:?}", prio))
}

#[no_mangle]
pub extern "system" fn Java_com_tasktrack_mvp_TaskTrackNative_nativeSummary(
    mut env: JNIEnv,
    _class: JClass,
) -> JObject {
    let st = state().lock().unwrap();
    let tasks: Vec<Task> = st.tasks.list();
    let summary = st.ai.summarize_tasks(&tasks);
    drop(st);
    to_jstring(&env, &summary)
}

#[no_mangle]
pub extern "system" fn Java_com_tasktrack_mvp_TaskTrackNative_nativeDashboardStats(
    mut env: JNIEnv,
    _class: JClass,
    user_id: JString,
) -> JObject {
    let user_id = jstring_to_string(&env, user_id);
    let st = state().lock().unwrap();
    let tasks: Vec<Task> = st.tasks.list()
        .into_iter()
        .filter(|t| t.assignee_id.as_ref() == Some(&user_id) || t.creator_id == user_id)
        .collect();
    let total = tasks.len();
    let done = tasks.iter().filter(|t| t.status == tasktrack_core::models::TaskStatus::Done).count();
    let overdue = tasks.iter().filter(|t| t.is_overdue()).count();
    let in_progress = tasks.iter().filter(|t| t.status == tasktrack_core::models::TaskStatus::InProgress).count();
    let stats = serde_json::json!({
        "total": total,
        "done": done,
        "inProgress": in_progress,
        "overdue": overdue,
        "userId": user_id
    });
    drop(st);
    to_jstring(&env, &stats)
}


#[no_mangle]
pub extern "system" fn Java_com_tasktrack_mvp_TaskTrackNative_nativeCheckIn(
    mut env: JNIEnv,
    _class: JClass,
    user_id: JString,
    date: JString,
) -> JObject {
    let user_id = jstring_to_string(&env, user_id);
    let date_str = jstring_to_string(&env, date);
    let date = chrono::NaiveDate::parse_from_str(&date_str, "%Y-%m-%d")
        .unwrap_or_else(|_| chrono::Utc::now().date_naive());
    let now = chrono::Utc::now();
    let st = state().lock().unwrap();
    let user = match st.users.get(&user_id) {
        Ok(u) => u,
        Err(_) => return to_jstring(&env, &format!("user not found: {}", user_id)),
    };
    drop(st);

    let mut st = state().lock().unwrap();
    let att = match check_in(
        &mut st.attendance,
        &user,
        date,
        now,
        None,
        None,
        None,
        AttendanceMethod::Gps,
    ) {
        Ok(a) => a,
        Err(e) => return to_jstring(&env, &format!("check-in error: {}", e)),
    };
    drop(st);
    json(&env, &att)
}

#[no_mangle]
pub extern "system" fn Java_com_tasktrack_mvp_TaskTrackNative_nativeCheckOut(
    mut env: JNIEnv,
    _class: JClass,
    attendance_id: JString,
) -> JObject {
    let attendance_id = jstring_to_string(&env, attendance_id);
    let now = chrono::Utc::now();
    let mut st = state().lock().unwrap();
    let att = match check_out(&mut st.attendance, &attendance_id, now) {
        Ok(a) => a,
        Err(e) => return to_jstring(&env, &format!("check-out error: {}", e)),
    };
    drop(st);
    json(&env, &att)
}


#[no_mangle]
pub extern "system" fn Java_com_tasktrack_mvp_TaskTrackNative_nativeCheckIn(
    mut env: JNIEnv,
    _class: JClass,
    user_id: JString,
    date: JString,
) -> JObject {
    let user_id = jstring_to_string(&env, user_id);
    let date_str = jstring_to_string(&env, date);
    let date = chrono::NaiveDate::parse_from_str(&date_str, "%Y-%m-%d")
        .unwrap_or_else(|_| chrono::Utc::now().date_naive());
    let now = chrono::Utc::now();
    let st = state().lock().unwrap();
    let user = match st.users.get(&user_id) {
        Ok(u) => u,
        Err(_) => return to_jstring(&env, &format!("user not found: {}", user_id)),
    };
    drop(st);

    let mut st = state().lock().unwrap();
    let att = match check_in(
        &mut st.attendance,
        &user,
        date,
        now,
        None,
        None,
        None,
        AttendanceMethod::Gps,
    ) {
        Ok(a) => a,
        Err(e) => return to_jstring(&env, &format!("check-in error: {}", e)),
    };
    drop(st);
    json(&env, &att)
}

#[no_mangle]
pub extern "system" fn Java_com_tasktrack_mvp_TaskTrackNative_nativeCheckOut(
    mut env: JNIEnv,
    _class: JClass,
    attendance_id: JString,
) -> JObject {
    let attendance_id = jstring_to_string(&env, attendance_id);
    let now = chrono::Utc::now();
    let mut st = state().lock().unwrap();
    let att = match check_out(&mut st.attendance, &attendance_id, now) {
        Ok(a) => a,
        Err(e) => return to_jstring(&env, &format!("check-out error: {}", e)),
    };
    drop(st);
    json(&env, &att)
}

#[no_mangle]
pub extern "system" fn Java_com_tasktrack_mvp_TaskTrackNative_nativeListAttendance(
    mut env: JNIEnv,
    _class: JClass,
    user_id: JString,
) -> JObject {
    let user_id = jstring_to_string(&env, user_id);
    let st = state().lock().unwrap();
    let atts: Vec<Attendance> = st.attendance.list()
        .into_iter()
        .filter(|a| a.user_id == user_id)
        .collect();
    drop(st);
    json(&env, &atts)
}

#[no_mangle]
pub extern "system" fn Java_com_tasktrack_mvp_TaskTrackNative_nativeSuggestPriority(
    mut env: JNIEnv,
    _class: JClass,
    task_json: JString,
) -> JObject {
    let task_json = jstring_to_string(&env, task_json);
    let task: Task = match serde_json::from_str(&task_json) {
        Ok(t) => t,
        Err(_) => return to_jstring(&env, &serde_json::json!({"error": "invalid task json"})),
    };
    let prio = state().lock().unwrap().ai.suggest_task_priority(&task);
    to_jstring(&env, &format!("{:?}", prio))
}

#[no_mangle]
pub extern "system" fn Java_com_tasktrack_mvp_TaskTrackNative_nativeSummary(
    mut env: JNIEnv,
    _class: JClass,
) -> JObject {
    let st = state().lock().unwrap();
    let tasks: Vec<Task> = st.tasks.list();
    let summary = st.ai.summarize_tasks(&tasks);
    drop(st);
    to_jstring(&env, &summary)
}

#[no_mangle]
pub extern "system" fn Java_com_tasktrack_mvp_TaskTrackNative_nativeDashboardStats(
    mut env: JNIEnv,
    _class: JClass,
    user_id: JString,
) -> JObject {
    let user_id = jstring_to_string(&env, user_id);
    let st = state().lock().unwrap();
    let tasks: Vec<Task> = st.tasks.list()
        .into_iter()
        .filter(|t| t.assignee_id.as_ref() == Some(&user_id) || t.creator_id == user_id)
        .collect();
    let total = tasks.len();
    let done = tasks.iter().filter(|t| t.status == tasktrack_core::models::TaskStatus::Done).count();
    let overdue = tasks.iter().filter(|t| t.is_overdue()).count();
    let in_progress = tasks.iter().filter(|t| t.status == tasktrack_core::models::TaskStatus::InProgress).count();
    let stats = serde_json::json!({
        "total": total,
        "done": done,
        "inProgress": in_progress,
        "overdue": overdue,
        "userId": user_id
    });
    drop(st);
    to_jstring(&env, &stats)
}


#[no_mangle]
pub extern "system" fn Java_com_tasktrack_mvp_TaskTrackNative_nativeCreateTask(
    mut env: JNIEnv,
    _class: JClass,
    title: JString,
    creator_id: JString,
    priority: JString,
    due_date: JString,
) -> JObject {
    let title = jstring_to_string(&env, title);
    let creator = jstring_to_string(&env, creator_id);
    let prio = match jstring_to_string(&env, priority).as_str() {
        "low" => TaskPriority::Low,
        "high" => TaskPriority::High,
        "urgent" => TaskPriority::Urgent,
        _ => TaskPriority::Medium,
    };
    let due = jstring_to_string(&env, due_date);
    let due_date = chrono::DateTime::parse_from_rfc3339(&due)
        .ok()
        .map(|d| d.with_timezone(&chrono::Utc));

    let mut task = Task::new(title, creator, prio, due_date);
    let ai_prio = state().lock().unwrap().ai.suggest_task_priority(&task);
    task.priority = ai_prio;

    let mut st = state().lock().unwrap();
    let _ = st.tasks.create(task.clone());
    drop(st);
    json(&env, &task)
}

#[no_mangle]
pub extern "system" fn Java_com_tasktrack_mvp_TaskTrackNative_nativeListTasks(
    mut env: JNIEnv,
    _class: JClass,
) -> JObject {
    let st = state().lock().unwrap();
    let tasks: Vec<tasktrack_core::models::Task> = st.tasks.list();
    drop(st);
    json(&env, &tasks)
}

#[no_mangle]
pub extern "system" fn Java_com_tasktrack_mvp_TaskTrackNative_nativeAssignTask(
    mut env: JNIEnv,
    _class: JClass,
    task_id: JString,
    user_id: JString,
) -> JObject {
    let task_id = jstring_to_string(&env, task_id);
    let user_id = jstring_to_string(&env, user_id);
    let mut st = state().lock().unwrap();
    let assignment = TaskAssignment {
        id: tasktrack_core::models::new_id(),
        task_id: task_id.clone(),
        user_id: user_id.clone(),
        assigned_by: user_id.clone(),
        assigned_at: chrono::Utc::now(),
    };
    if let Ok(mut t) = st.tasks.get(&task_id) {
        t.assignee_id = Some(user_id.clone());
        let _ = st.tasks.update(&task_id, t);
    }
    let _ = st.assignments.create(assignment);
    drop(st);
    to_jstring(&env, &task_id)
}

#[no_mangle]
pub extern "system" fn Java_com_tasktrack_mvp_TaskTrackNative_nativeSetTaskStatus(
    mut env: JNIEnv,
    _class: JClass,
    task_id: JString,
    status: JString,
) -> JObject {
    let task_id = jstring_to_string(&env, task_id);
    let status_str = jstring_to_string(&env, status);
    let new_status = match status_str.as_str() {
        "Todo" => tasktrack_core::models::TaskStatus::Todo,
        "InProgress" => tasktrack_core::models::TaskStatus::InProgress,
        "Review" => tasktrack_core::models::TaskStatus::Review,
        "Done" => tasktrack_core::models::TaskStatus::Done,
        "Cancelled" => tasktrack_core::models::TaskStatus::Cancelled,
        _ => tasktrack_core::models::TaskStatus::Todo,
    };
    let mut st = state().lock().unwrap();
    let mut t = match st.tasks.get(&task_id) {
        Ok(t) => t,
        Err(e) => return to_jstring(&env, &format!("task not found: {}", e)),
    };
    t.status = new_status;
    t.updated_at = chrono::Utc::now();
    let _ = st.tasks.update(&task_id, t.clone());
    drop(st);
    json(&env, &t)
}


// ---------------------------------------------------------------------------
// Export JNI
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "system" fn Java_com_tasktrack_mvp_TaskTrackNative_nativeInit(
    mut _env: JNIEnv,
    _class: JClass,
) {
    let _ = state();
    log::info!("TaskTrack native state initialized");
}

#[no_mangle]
pub extern "system" fn Java_com_tasktrack_mvp_TaskTrackNative_nativeLogin(
    mut env: JNIEnv,
    _class: JClass,
    email: JString,
    password: JString,
) -> JObject {
    let email = jstring_to_string(&env, email);
    let _password = jstring_to_string(&env, password);
    let st = state().lock().unwrap();
    let user = st.users.list().into_iter().find(|u| u.email == email);
    drop(st);
    match user {
        Some(u) => to_jstring(&env, &serde_json::json!({"userId": u.id, "name": u.name, "role": format!("{:?}", u.role)})),
        None => to_jstring(&env, &serde_json::json!({"error": "user not found"})),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_tasktrack_mvp_TaskTrackNative_nativeCreateUser(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
    email: JString,
    role: JString,
) -> JObject {
    let role = match jstring_to_string(&env, role).as_str() {
        "admin" => Role::Admin,
        "manager" => Role::Manager,
        _ => Role::Member,
    };
    let user = User::new(
        jstring_to_string(&env, name),
        jstring_to_string(&env, email),
        role,
    );
    let id = user.id.clone();
    let mut st = state().lock().unwrap();
    let _ = st.users.create(user);
    drop(st);
    to_jstring(&env, &id)
}
