//! # tracker.rs
//!
//! Pelacakan lokasi GPS dan perhitungan jarak antara dua titik koordinat
//! menggunakan rumus haversine. Semua operasi bersifat lokal.

use crate::models::{Id, LocationTrack, User};
use crate::repository::Repository;
use chrono::{DateTime, Utc};

// ---------------------------------------------------------------------------
// Catat lokasi
// ---------------------------------------------------------------------------

/// Menyimpan satu titik lokasi pengguna ke repository.
///
/// Parameter:
/// - `repo`: repository lokasi yang bersifat mutable.
/// - `user`: user yang terkait dengan titik lokasi.
/// - `latitude`: garis lintang.
/// - `longitude`: garis bujur.
/// - `accuracy`: akurasi GPS dalam meter.
/// - `timestamp`: waktu pencatatan.
pub fn record_location<R: Repository<Item = LocationTrack>>(
    repo: &mut R,
    user: &User,
    latitude: f64,
    longitude: f64,
    accuracy: f32,
    timestamp: DateTime<Utc>,
) -> crate::repository::RepoResult<LocationTrack> {
    let track = LocationTrack {
        id: crate::models::new_id(),
        user_id: user.id.clone(),
        latitude,
        longitude,
        accuracy,
        timestamp,
    };
    repo.create(track.clone())?;
    Ok(track)
}

// ---------------------------------------------------------------------------
// Query lokasi dalam rentang waktu
// ---------------------------------------------------------------------------

/// Mengambil semua titik lokasi suatu user dalam rentang `[from, to]`.
pub fn tracks_in_range<R: Repository<Item = LocationTrack>>(
    repo: &R,
    user_id: &Id,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> Vec<LocationTrack> {
    repo.list()
        .into_iter()
        .filter(|t| t.user_id == *user_id && t.timestamp >= from && t.timestamp <= to)
        .collect()
}

// ---------------------------------------------------------------------------
// Haversine distance
// ---------------------------------------------------------------------------

/// Menghitung jarak approximasi (meter) antara dua titik koordinat di bumi.
///
/// Menggunakan rumus haversine dengan radius bumi 6.371.000 meter.
pub fn distance_m(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    const R: f64 = 6_371_000.0;
    let to_rad = |g: f64| g.to_radians();
    let dlat = to_rad(lat2 - lat1);
    let dlon = to_rad(lon2 - lon1);
    let a = (dlat / 2.0).sin().powi(2)
        + to_rad(lat1).cos() * to_rad(lat2).cos() * (dlon / 2.0).sin().powi(2);
    2.0 * R * a.sqrt().asin()
}
