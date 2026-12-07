//! # repository.rs
//!
//! Abstraksi lapisan akses data untuk TaskTrack MVP.
//! Mendukung dua implementasi:
//! - `InMemoryRepository` (default): menyimpan di RAM, cocok untuk prototyping.
//! - `SqliteRepository` (fitur `sqlite`): penyimpanan persisten di SQLite lokal,
//!   appropriate untuk Android offline.
//!
//! Semua entitas harus mengimplementasikan trait `Entity` untuk mengekspos `id()`.

use crate::models::{Attendance, Id, Schedule, Task, TaskAssignment, Team, User};

/// Hasil operasi repository.
pub type RepoResult<T> = Result<T, RepositoryError>;

/// Kesalahan yang dapat terjadi dalam operasi repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepositoryError {
    /// Item dengan id tersebut tidak ditemukan.
    NotFound(Id),
    /// Item dengan id tersebut sudah ada saat create.
    AlreadyExists(Id),
    /// Masukan tidak valid.
    InvalidInput(String),
    /// Kesalahan lapisan penyimpanan (SQLite, I/O, dll.).
    Storage(String),
}

impl std::fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RepositoryError::NotFound(id) => write!(f, "not found: {}", id),
            RepositoryError::AlreadyExists(id) => write!(f, "already exists: {}", id),
            RepositoryError::InvalidInput(msg) => write!(f, "invalid input: {}", msg),
            RepositoryError::Storage(msg) => write!(f, "storage error: {}", msg),
        }
    }
}

impl std::error::Error for RepositoryError {}

/// Setiap entitas domain harus memiliki id yang immutable.
pub trait Entity {
    fn id(&self) -> &Id;
}

/// Trait inti untuk operasi CRUD pada satu jenis entitas.
pub trait Repository {
    type Item: Entity + Clone;

    /// Menyimpan item baru. Mengembalikan `AlreadyExists` jika id sudah ada.
    fn create(&mut self, item: Self::Item) -> RepoResult<()>;

    /// Mengambil item berdasarkan id.
    fn get(&self, id: &Id) -> RepoResult<Self::Item>;

    /// Mengambil semua item.
    fn list(&self) -> Vec<Self::Item>;

    /// Mengganti item yang sudah ada berdasarkan id.
    fn update(&mut self, id: &Id, item: Self::Item) -> RepoResult<()>;

    /// Menghapus item berdasarkan id.
    fn delete(&mut self, id: &Id) -> RepoResult<Self::Item>;
}

// ---------------------------------------------------------------------------
// Trait aliases per agregat
// ---------------------------------------------------------------------------

pub trait UserRepository: Repository<Item = User> {}
pub trait TaskRepository: Repository<Item = Task> {}
pub trait TeamRepository: Repository<Item = Team> {}
pub trait AttendanceRepository: Repository<Item = Attendance> {}
pub trait ScheduleRepository: Repository<Item = Schedule> {}
pub trait AssignmentRepository: Repository<Item = TaskAssignment> {}

impl<T> UserRepository for T where T: Repository<Item = User> {}
impl<T> TaskRepository for T where T: Repository<Item = Task> {}
impl<T> TeamRepository for T where T: Repository<Item = Team> {}
impl<T> AttendanceRepository for T where T: Repository<Item = Attendance> {}
impl<T> ScheduleRepository for T where T: Repository<Item = Schedule> {}
impl<T> AssignmentRepository for T where T: Repository<Item = TaskAssignment> {}

// ---------------------------------------------------------------------------
// Entity implementations
// ---------------------------------------------------------------------------

macro_rules! impl_entity {
    ($ty:ty) => {
        impl Entity for $ty {
            fn id(&self) -> &Id {
                &self.id
            }
        }
    };
}
impl_entity!(User);
impl_entity!(Task);
impl_entity!(Team);
impl_entity!(Attendance);
impl_entity!(Schedule);
impl_entity!(TaskAssignment);

// ---------------------------------------------------------------------------
// In-memory implementation (default)
// ---------------------------------------------------------------------------

use std::collections::HashMap;
use std::sync::RwLock;

/// Repository thread-safe di memori. Data hilang saat proses ditutup.
pub struct InMemoryRepository<T: Entity + Clone> {
    store: RwLock<HashMap<Id, T>>,
}

impl<T: Entity + Clone> InMemoryRepository<T> {
    pub fn new() -> Self {
        Self {
            store: RwLock::new(HashMap::new()),
        }
    }
}

impl<T: Entity + Clone> Default for InMemoryRepository<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Entity + Clone> Repository for InMemoryRepository<T> {
    type Item = T;

    fn create(&mut self, item: T) -> RepoResult<()> {
        let id = item.id().clone();
        if self.store.read().unwrap().contains_key(&id) {
            return Err(RepositoryError::AlreadyExists(id));
        }
        self.store.write().unwrap().insert(id, item);
        Ok(())
    }

    fn get(&self, id: &Id) -> RepoResult<T> {
        self.store
            .read()
            .unwrap()
            .get(id)
            .cloned()
            .ok_or(RepositoryError::NotFound(id.clone()))
    }

    fn list(&self) -> Vec<T> {
        self.store.read().unwrap().values().cloned().collect()
    }

    fn update(&mut self, id: &Id, item: T) -> RepoResult<()> {
        if self.store.write().unwrap().insert(id.clone(), item).is_some() {
            Ok(())
        } else {
            Err(RepositoryError::NotFound(id.clone()))
        }
    }

    fn delete(&mut self, id: &Id) -> RepoResult<T> {
        self.store
            .write()
            .unwrap()
            .remove(id)
            .ok_or(RepositoryError::NotFound(id.clone()))
    }
}
