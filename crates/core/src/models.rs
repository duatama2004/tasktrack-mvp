//! # models.rs
//!
//! Definisi semua entitas data dan value object untuk TaskTrack MVP.
//! Setiap struct mengimplementasikan `Serialize` / `Deserialize` (serde) agar
//! dapat dikonversi ke JSON saat berkomunikasi dengan lapisan JNI / Kotlin.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Tipe alias untuk identifikasi unik setiap entitas.
pub type Id = String;

/// Menghasilkan ID baru berupa UUID v4 dalam bentuk string.
pub fn new_id() -> Id {
    Uuid::new_v4().to_string()
}

// ---------------------------------------------------------------------------
// Users & Teams
// ---------------------------------------------------------------------------

/// Peran pengguna dalam sistem.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Role {
    Admin,
    Manager,
    Member,
}

impl std::fmt::Display for Role {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Role::Admin => write!(f, "Admin"),
            Role::Manager => write!(f, "Manager"),
            Role::Member => write!(f, "Member"),
        }
    }
}

/// Data pengguna sistem.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Id,
    pub name: String,
    pub email: String,
    pub password_hash: Option<String>,
    pub role: Role,
    pub avatar_url: Option<String>,
    pub phone: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

impl User {
    /// Membuat user baru dengan ID otomatis.
    pub fn new(name: String, email: String, role: Role) -> Self {
        Self {
            id: new_id(),
            name,
            email,
            password_hash: None,
            role,
            avatar_url: None,
            phone: None,
            is_active: true,
            created_at: Utc::now(),
        }
    }
}

/// Anggota tim.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamMember {
    pub user_id: Id,
    pub joined_at: DateTime<Utc>,
    pub is_owner: bool,
}

/// Tim kerja.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Team {
    pub id: Id,
    pub name: String,
    pub owner_id: Id,
    pub members: Vec<TeamMember>,
    pub created_at: DateTime<Utc>,
}

impl Team {
    /// Membuat tim baru dengan owner sebagai anggota pertama.
    pub fn new(name: String, owner_id: Id) -> Self {
        Self {
            id: new_id(),
            name,
            owner_id,
            members: vec![TeamMember {
                user_id: owner_id.clone(),
                joined_at: Utc::now(),
                is_owner: true,
            }],
            created_at: Utc::now(),
        }
    }
}

// ---------------------------------------------------------------------------
// Tasks
// ---------------------------------------------------------------------------

/// Status siklus hidup tugas.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TaskStatus {
    Todo,
    InProgress,
    Review,
    Done,
    Cancelled,
}

impl std::fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskStatus::Todo => write!(f, "Todo"),
            TaskStatus::InProgress => write!(f, "InProgress"),
            TaskStatus::Review => write!(f, "Review"),
            TaskStatus::Done => write!(f, "Done"),
            TaskStatus::Cancelled => write!(f, "Cancelled"),
        }
    }
}

/// Prioritas tugas.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub enum TaskPriority {
    Low,
    Medium,
    High,
    Urgent,
}

impl std::fmt::Display for TaskPriority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskPriority::Low => write!(f, "Low"),
            TaskPriority::Medium => write!(f, "Medium"),
            TaskPriority::High => write!(f, "High"),
            TaskPriority::Urgent => write!(f, "Urgent"),
        }
    }
}

/// Entitas tugas utama.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: Id,
    pub title: String,
    pub description: Option<String>,
    pub status: TaskStatus,
    pub priority: TaskPriority,
    pub assignee_id: Option<Id>,
    pub creator_id: Id,
    pub team_id: Option<Id>,
    pub due_date: Option<DateTime<Utc>>,
    pub estimated_hours: Option<f32>,
    pub actual_hours: f32,
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Task {
    /// Membuat tugas baru dengan status default `Todo`.
    pub fn new(
        title: String,
        creator_id: Id,
        priority: TaskPriority,
        due_date: Option<DateTime<Utc>>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: new_id(),
            title,
            description: None,
            status: TaskStatus::Todo,
            priority,
            assignee_id: None,
            creator_id,
            team_id: None,
            due_date,
            estimated_hours: None,
            actual_hours: 0.0,
            tags: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }

// ---------------------------------------------------------------------------
// Scheduling
// ---------------------------------------------------------------------------

/// Pola pengulangan jadwal.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ScheduleRecurrence {
    None,
    Daily,
    Weekly,
    Monthly,
}

/// Entitas jadwal kegiatan.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schedule {
    pub id: Id,
    pub title: String,
    pub description: Option<String>,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub task_id: Option<Id>,
    pub user_id: Id,
    pub recurrence: ScheduleRecurrence,
    pub reminder_minutes: i32,
    pub is_completed: bool,
    pub created_at: DateTime<Utc>,
}

/// Slot waktu yang tersedia untuk saran jadwal.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleSlot {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
    pub user_id: Id,
    pub suggested_task_id: Option<Id>,
    pub reason: Option<String>,
}

// ---------------------------------------------------------------------------
// Attendance
// ---------------------------------------------------------------------------

/// Metode verifikasi absensi.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AttendanceMethod {
    Gps,
    Qr,
    Face,
    Manual,
}

/// Status hasil absensi.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AttendanceStatus {
    Present,
    Late,
    Absent,
    HalfDay,
}

impl std::fmt::Display for AttendanceStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AttendanceStatus::Present => write!(f, "Present"),
            AttendanceStatus::Late => write!(f, "Late"),
            AttendanceStatus::Absent => write!(f, "Absent"),
            AttendanceStatus::HalfDay => write!(f, "HalfDay"),
        }
    }
}

/// Rekaman absensi satu hari.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attendance {
    pub id: Id,
    pub user_id: Id,
    pub date: NaiveDate,
    pub check_in: Option<DateTime<Utc>>,
    pub check_out: Option<DateTime<Utc>>,
    pub location: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub method: AttendanceMethod,
    pub status: AttendanceStatus,
    pub selfie_url: Option<String>,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// ---------------------------------------------------------------------------
// Location Tracking
// ---------------------------------------------------------------------------

/// Titik lokasi GPS yang dicatat.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocationTrack {
    pub id: Id,
    pub user_id: Id,
    pub latitude: f64,
    pub longitude: f64,
    pub accuracy: f32,
    pub timestamp: DateTime<Utc>,
}

// ---------------------------------------------------------------------------
// AI
// ---------------------------------------------------------------------------

/// Saran yang dihasilkan oleh AI Engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AISuggestion {
    pub id: Id,
    pub kind: AIKind,
    pub payload: serde_json::Value,
    pub confidence: f32,
    pub created_at: DateTime<Utc>,
}

/// Jenis saran AI.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AIKind {
    TaskPriority,
    ScheduleSuggestion,
    AttendanceAnomaly,
    WorkloadBalance,
    Summary,
}


    /// Mengecek apakah tugas telah melewati tenggat waktu dan belum selesai.
    pub fn is_overdue(&self) -> bool {
        matches!(
            self.due_date,
            Some(d) if d < Utc::now() && self.status != TaskStatus::Done
        )
    }
}

/// Rekaman pembagian tugas ke seorang user.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskAssignment {
    pub id: Id,
    pub task_id: Id,
    pub user_id: Id,
    pub assigned_by: Id,
    pub assigned_at: DateTime<Utc>,
}
