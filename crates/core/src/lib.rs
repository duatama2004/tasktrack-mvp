//! # TaskTrack Core
//!
//! Logika bisnis murni untuk aplikasi manajemen tugas, penjadwalan, pembagian
//! tugas tim, dan absensi. Semua kode dalam crate ini **tidak bergantung pada
//! Android** dan berjalan sepenuhnya **offline** (tanpa koneksi internet).
//!
//! ## Modul Publik
//! - `models` — entitas data (User, Task, Team, Attendance, Schedule, …)
//! - `repository` — trait Repository + implementasi in-memory & SQLite
//! - `scheduler` — penjadwalan, slot bebas, prioritas otomatis
//! - `attendance` — absensi check-in/check-out, status otomatis
//! - `tracker` — pelacakan lokasi GPS, haversine
//! - `ai` — AI Engine lokal (MockAIEngine, offline)
//! - `sync` — sinkronisasi offline-first (stub)

pub mod ai;
pub mod attendance;
pub mod models;
pub mod repository;
pub mod scheduler;
pub mod sync;
pub mod tracker;

// Re-export tipe umum agar mudah digunakan oleh crate android dan tes.
pub use models::{
    Attendance, AttendanceMethod, AttendanceStatus, LocationTrack, Role, Schedule,
    ScheduleRecurrence, Task, TaskPriority, TaskStatus, Team, TeamMember, User,
};
pub use repository::{InMemoryRepository, Repository, SqliteRepository};
