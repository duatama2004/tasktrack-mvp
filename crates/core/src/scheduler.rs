//! # scheduler.rs
//!
//! Logika penjadwalan tugas dan rekomendasi prioritas otomatis.
//! Semua fungsi bersifat murni (pure), tidak bergantung jaringan,
//! dan mudah diuji dengan unit test.

use crate::models::{Id, Schedule, ScheduleRecurrence, ScheduleSlot, Task, TaskPriority, User};
use crate::repository::{Repository, TaskRepository};
use chrono::{DateTime, Utc};

// ---------------------------------------------------------------------------
// Slot waktu bebas
// ---------------------------------------------------------------------------

/// Mencari slot waktu kosong untuk seorang user dalam rentang `[start, end]`.
///
/// Parameter:
/// - `user`: user yang dicari slotnya (hanya digunakan untuk `user_id` pada slot).
/// - `tasks`: daftar tugas yang tenggat waktunya akan dihindari.
/// - `start`: batas waktu awal pencarian.
/// - `end`: batas waktu akhir pencarian.
/// - `duration_minutes`: durasi slot yang diinginkan (menit).
///
/// Mengembalikan vektor `ScheduleSlot` yang tidak bertabrakan dengan tenggat waktu tugas.
pub fn find_free_slots(
    user: &User,
    tasks: &[Task],
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    duration_minutes: i32,
) -> Vec<ScheduleSlot> {
    let mut slots = Vec::new();
    let mut cursor = start;
    while cursor + chrono::Duration::minutes(duration_minutes as i64) <= end {
        let slot_end = cursor + chrono::Duration::minutes(duration_minutes as i64);
        let conflicts = tasks.iter().any(|t| {
            t.due_date.map_or(false, |d| d >= cursor && d <= slot_end)
        });
        if !conflicts {
            slots.push(ScheduleSlot {
                start: cursor,
                end: slot_end,
                user_id: user.id.clone(),
                suggested_task_id: None,
                reason: Some("slot kosong".to_string()),
            });
        }
        cursor = cursor + chrono::Duration::minutes(15);
    }
    slots
}

// ---------------------------------------------------------------------------
// Buat jadwal dari tugas
// ---------------------------------------------------------------------------

/// Membuat entitas `Schedule` dari sebuah `Task` dan menyimpannya ke repository.
///
/// Durasi jadwal default adalah 2 jam dari waktu mulai.
pub fn schedule_from_task(
    repo: &mut dyn TaskRepository,
    task: &Task,
    user_id: Id,
    start: DateTime<Utc>,
) -> crate::repository::RepoResult<Schedule> {
    let end = start + chrono::Duration::hours(2);
    let schedule = Schedule {
        id: crate::models::new_id(),
        title: format!("{}", task.title),
        description: task.description.clone(),
        start_time: start,
        end_time: end,
        task_id: Some(task.id.clone()),
        user_id,
        recurrence: ScheduleRecurrence::None,
        reminder_minutes: 15,
        is_completed: false,
        created_at: Utc::now(),
    };
    repo.create(schedule.clone())?;
    Ok(schedule)
}

// ---------------------------------------------------------------------------
// Overdue & prioritas otomatis
// ---------------------------------------------------------------------------

/// Mengecek apakah tugas telah melewati tenggat waktu dan belum selesai.
pub fn is_overdue(task: &Task) -> bool {
    task.is_overdue()
}

/// Memberikan prioritas disarankan berdasarkan waktu tersisa hingga tenggat waktu.
///
/// Aturan:
/// - ≤ 24 jam  → `Urgent`
/// - ≤ 72 jam  → `High`
/// - ≤ 168 jam → `Medium`
/// - lebih lama atau tidak ada tenggat → `Low`
pub fn suggest_priority(task: &Task) -> TaskPriority {
    match task.due_date {
        Some(d) => {
            let hours = d.signed_duration_since(Utc::now()).num_hours();
            if hours <= 24 {
                TaskPriority::Urgent
            } else if hours <= 72 {
                TaskPriority::High
            } else if hours <= 168 {
                TaskPriority::Medium
            } else {
                TaskPriority::Low
            }
        }
        None => TaskPriority::Medium,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Role;
    use crate::repository::InMemoryRepository;
    use chrono::TimeZone;

    #[test]
    fn suggest_urgent_when_soon() {
        let mut repo: InMemoryRepository<Task> = InMemoryRepository::new();
        let user = User::new("Andi".into(), "andi@example.com".into(), Role::Member);
        let task = Task::new(
            "Finish report".into(),
            user.id.clone(),
            TaskPriority::Medium,
            Some(Utc::now() + chrono::Duration::hours(10)),
        );
        repo.create(task.clone()).unwrap();
        let s = suggest_priority(&task);
        assert_eq!(s, TaskPriority::Urgent);
        let slot = schedule_from_task(&mut repo, &task, user.id, Utc::now()).unwrap();
        assert!(slot.task_id.is_some());
    }
}
