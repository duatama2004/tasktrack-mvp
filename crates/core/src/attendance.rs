//! # attendance.rs
//!
//! Manajemen absensi karyawan: check-in, check-out, dan deteksi status otomatis
//! (Present / Late / HalfDay). Semua logika berjalan lokal, tanpa jaringan.

use crate::models::{Attendance, AttendanceMethod, AttendanceStatus, Id, NaiveDate, User};
use crate::repository::{AttendanceRepository, Repository};
use chrono::{DateTime, Utc};

// ---------------------------------------------------------------------------
// Konstanta
// ---------------------------------------------------------------------------

/// Jam mulai shift kerja default (08:00).
pub const DEFAULT_SHIFT_START_HOUR: u32 = 8;
/// Jam selesai shift kerja default (17:00).
pub const DEFAULT_SHIFT_END_HOUR: u32 = 17;
/// Ambang batas terlambat dalam menit (15 menit).
pub const LATE_THRESHOLD_MINUTES: i64 = 15;

// ---------------------------------------------------------------------------
// Check-in
// ---------------------------------------------------------------------------

/// Mencatat check-in pengguna dan menentukan status otomatis.
///
/// Parameter:
/// - `repo`: repository absensi yang bersifat mutable.
/// - `user`: data user yang check-in.
/// - `date`: tanggal absensi.
/// - `now`: waktu saat ini (digunakan untuk menghitung keterlambatan).
/// - `location`: nama lokasi opsional.
/// - `lat`, `lon`: koordinat GPS opsional.
/// - `method`: metode verifikasi (Gps, Qr, Face, Manual).
///
/// Logika status:
/// - `Present`: check-in pada atau sebelum 08:15.
/// - `Late`: check-in antara 08:16 dan 10:00 (≤ 120 menit keterlambatan).
/// - `HalfDay`: check-in setelah 10:00 (> 120 menit keterlambatan).
pub fn check_in(
    repo: &mut dyn AttendanceRepository,
    user: &User,
    date: NaiveDate,
    now: DateTime<Utc>,
    location: Option<String>,
    lat: Option<f64>,
    lon: Option<f64>,
    method: AttendanceMethod,
) -> crate::repository::RepoResult<Attendance> {
    let shift_start = date
        .and_hms_opt(DEFAULT_SHIFT_START_HOUR, 0, 0)
        .unwrap()
        .and_utc();
    let late_minutes = (now - shift_start).num_minutes();
    let status = if late_minutes <= LATE_THRESHOLD_MINUTES {
        AttendanceStatus::Present
    } else if late_minutes <= 120 {
        AttendanceStatus::Late
    } else {
        AttendanceStatus::HalfDay
    };

    let attendance = Attendance {
        id: crate::models::new_id(),
        user_id: user.id.clone(),
        date,
        check_in: Some(now),
        check_out: None,
        location,
        latitude: lat,
        longitude: lon,
        method,
        status,
        selfie_url: None,
        note: None,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    };
    repo.create(attendance.clone())?;
    Ok(attendance)
}

// ---------------------------------------------------------------------------
// Check-out
// ---------------------------------------------------------------------------

/// Mencatat waktu check-out pada rekaman absensi yang sudah ada.
pub fn check_out(
    repo: &mut dyn AttendanceRepository,
    id: &Id,
    now: DateTime<Utc>,
) -> crate::repository::RepoResult<Attendance> {
    let mut att = repo.get(id)?;
    att.check_out = Some(now);
    att.updated_at = Utc::now();
    repo.update(id, att.clone())?;
    Ok(att)
}

// ---------------------------------------------------------------------------
// Ringkasan harian
// ---------------------------------------------------------------------------

/// Mengambil semua absensi suatu user pada tanggal tertentu.
pub fn daily_summary(repo: &dyn AttendanceRepository, user_id: &Id, date: NaiveDate) -> Vec<Attendance> {
    repo.list()
        .into_iter()
        .filter(|a| a.user_id == *user_id && a.date == date)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Role;
    use crate::repository::InMemoryRepository;
    use chrono::{NaiveDate, TimeZone};

    #[test]
    fn check_in_late_marked_late() {
        let mut repo: InMemoryRepository<Attendance> = InMemoryRepository::new();
        let user = User::new("Budi".into(), "budi@example.com".into(), Role::Member);
        let date = NaiveDate::from_ymd_opt(2024, 1, 15).unwrap();
        // 09:00 => 60 menit terlambat -> Late
        let now = Utc.ymd(2024, 1, 15).and_hms(9, 0, 0);
        let att = check_in(
            &mut repo, &user, date, now, None, None, None, AttendanceMethod::Gps,
        )
        .unwrap();
        assert_eq!(att.status, AttendanceStatus::Late);
    }
}
