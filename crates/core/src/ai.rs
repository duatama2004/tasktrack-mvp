//! # ai.rs
//!
//! Integrasi Artificial Intelligence yang berjalan **offline** (lokal).
//! Tidak memerlukan server, API key, atau koneksi internet.
//!
//! Implementasi default `MockAIEngine` bersifat deterministik dan cocok untuk MVP.
//! Untuk produksi, implementasikan trait `AIEngine` dengan model ML on-device
//! atau panggilan ke layanan AI lokal.

use crate::models::{
    AIKind, AISuggestion, Attendance, AttendanceStatus, Id, Schedule, ScheduleSlot, Task,
    TaskPriority, User,
};
use crate::repository::{AttendanceRepository, Repository, TaskRepository};
use chrono::{DateTime, Utc};

// ---------------------------------------------------------------------------
// Trait AIEngine
// ---------------------------------------------------------------------------

/// Antarmuka mesin AI untuk rekomendasi tugas, jadwal, dan deteksi anomali.
pub trait AIEngine: Send + Sync {
    /// Memberikan prioritas disarankan untuk sebuah tugas.
    fn suggest_task_priority(&self, task: &Task) -> TaskPriority;

    /// Memberikan daftar slot jadwal saran untuk setiap user aktif.
    fn suggest_schedule(&self, task: &Task, users: &[User]) -> Vec<ScheduleSlot>;

    /// Mendeteksi anomali absensi (Absent atau HalfDay).
    fn detect_attendance_anomaly(&self, attendance: &Attendance) -> bool;

    /// Membuat ringkasan teks dari daftar tugas.
    fn summarize_tasks(&self, tasks: &[Task]) -> String;

    /// Mengembalikan jenis AI yang digunakan.
    fn kind(&self) -> AIKind;
}

// ---------------------------------------------------------------------------
// MockAIEngine (implementasi default, offline)
// ---------------------------------------------------------------------------

/// Mesin AI mock yang deterministik dan tidak perlu jaringan.
pub struct MockAIEngine;

impl AIEngine for MockAIEngine {
    fn suggest_task_priority(&self, task: &Task) -> TaskPriority {
        match task.due_date {
            Some(d) => {
                let h = d.signed_duration_since(Utc::now()).num_hours();
                if h <= 24 {
                    TaskPriority::Urgent
                } else if h <= 72 {
                    TaskPriority::High
                } else if h <= 168 {
                    TaskPriority::Medium
                } else {
                    TaskPriority::Low
                }
            }
            None => TaskPriority::Medium,
        }
    }

    fn suggest_schedule(&self, task: &Task, users: &[User]) -> Vec<ScheduleSlot> {
        let now = Utc::now();
        let start = now + chrono::Duration::hours(1);
        let end = start + chrono::Duration::hours(2);
        users
            .iter()
            .filter(|u| u.is_active)
            .map(|u| ScheduleSlot {
                start,
                end,
                user_id: u.id.clone(),
                suggested_task_id: Some(task.id.clone()),
                reason: Some("AI: beban kerja seimbang".to_string()),
            })
            .collect()
    }

    fn detect_attendance_anomaly(&self, attendance: &Attendance) -> bool {
        matches!(
            attendance.status,
            AttendanceStatus::Absent | AttendanceStatus::HalfDay
        )
    }

    fn summarize_tasks(&self, tasks: &[Task]) -> String {
        let total = tasks.len();
        let done = tasks
            .iter()
            .filter(|t| t.status == crate::models::TaskStatus::Done)
            .count();
        let overdue = tasks.iter().filter(|t| t.is_overdue()).count();
        format!(
            "Ringkasan AI: {} tugas, {} selesai, {} terlewat waktu.",
            total, done, overdue
        )
    }

    fn kind(&self) -> AIKind {
        AIKind::Summary
    }
}

// ---------------------------------------------------------------------------
// Fungsi pembantu
// ---------------------------------------------------------------------------

/// Membuat objek `AISuggestion` dari hasil AI.
pub fn generate_ai_suggestion(
    kind: AIKind,
    payload: serde_json::Value,
    confidence: f32,
) -> AISuggestion {
    AISuggestion {
        id: crate::models::new_id(),
        kind,
        payload,
        confidence,
        created_at: Utc::now(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Role;
    use chrono::TimeZone;

    #[test]
    fn mock_ai_detects_absence() {
        let engine = MockAIEngine;
        let att = Attendance {
            id: "1".into(),
            user_id: "u".into(),
            date: chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            check_in: None,
            check_out: None,
            location: None,
            latitude: None,
            longitude: None,
            method: crate::models::AttendanceMethod::Gps,
            status: AttendanceStatus::Absent,
            selfie_url: None,
            note: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        assert!(engine.detect_attendance_anomaly(&att));
    }

    #[test]
    fn mock_ai_summary() {
        let engine = MockAIEngine;
        let tasks = vec![];
        let s = engine.summarize_tasks(&tasks);
        assert!(s.contains("Ringkasan AI"));
    }
}
