//! # sync.rs
//!
//! Sinkronisasi data antara penyimpanan lokal dan server (placeholder untuk masa depan).
//! Dalam MVP, semua operasi bersifat **offline** dan tidak ada jaringan yang terlibat.
//! Implementasi `OfflineSyncEngine` adalah stub yang siap diperluas.

use crate::models::{Attendance, Id, Schedule, Task, TaskAssignment, Team, User};
use crate::repository::Repository;

// ---------------------------------------------------------------------------
// Perubahan yang ingin di-sinkronkan
// ---------------------------------------------------------------------------

/// Representasi perubahan data yang dapat di-push atau di-pull ke server.
pub enum Change {
    User(User),
    Task(Task),
    Team(Team),
    Attendance(Attendance),
    Schedule(Schedule),
    Assignment(TaskAssignment),
}

/// Hasil operasi sinkronisasi.
pub struct SyncResult {
    pub pushed: usize,
    pub pulled: usize,
    pub conflicts: usize,
}

// ---------------------------------------------------------------------------
// Trait SyncEngine
// ---------------------------------------------------------------------------

/// Antarmuka sinkronisasi data.
pub trait SyncEngine {
    /// Mengirim perubahan lokal ke server.
    fn push(&mut self, changes: Vec<Change>) -> crate::repository::RepoResult<SyncResult>;

    /// Mengambil data terbaru dari server.
    fn pull(&mut self) -> crate::repository::RepoResult<SyncResult>;

    /// Menyelesaikan konflik antara data lokal dan remote.
    fn resolve_conflict(&self, local: &str, remote: &str) -> crate::repository::RepoResult<String>;
}

// ---------------------------------------------------------------------------
// OfflineSyncEngine (stub untuk MVP)
// ---------------------------------------------------------------------------

/// Implementasi sinkronisasi yang tidak melakukan apa-apa (offline-first).
/// Cocok untuk MVP tanpa koneksi internet.
pub struct OfflineSyncEngine;

impl SyncEngine for OfflineSyncEngine {
    fn push(&mut self, _changes: Vec<Change>) -> crate::repository::RepoResult<SyncResult> {
        Ok(SyncResult {
            pushed: 0,
            pulled: 0,
            conflicts: 0,
        })
    }

    fn pull(&mut self) -> crate::repository::RepoResult<SyncResult> {
        Ok(SyncResult {
            pushed: 0,
            pulled: 0,
            conflicts: 0,
        })
    }

    fn resolve_conflict(&self, _local: &str, _remote: &str) -> crate::repository::RepoResult<String> {
        Ok("local".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_sync_noop() {
        let mut eng = OfflineSyncEngine;
        let r = eng.push(vec![]).unwrap();
        assert_eq!(r.pushed, 0);
    }
}
