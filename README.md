# TaskTrack MVP — Aplikasi Manajemen Tim, Penjadwalan, Tracking & Absensi (Rust + Android)

## Deskripsi Singkat
TaskTrack MVP adalah aplikasi Android untuk manajemen tugas, penjadwalan, pembagian tugas ke tim, dan absensi karyawan. Ditulis dalam bahasa **Rust** untuk logika inti dan **Kotlin** untuk antarmuka Android. Aplikasi ini berjalan sepenuhnya **offline** (tanpa koneksi internet): semua data disimpan secara lokal di SQLite di perangkat, dan AI menggunakan engine lokal (mock deterministik) yang tidak memerlukan server eksternal.

## Arsitektur
```
+---------------------+      JNI      +---------------------------+
|   Kotlin / Android  | <==========>  |    Rust Core (CDYLIB)   |
|  (UI, Activities)   |               |  - Models & Repository  |
+---------------------+               |  - Scheduler            |
                                      |  - Attendance           |
                                      |  - Tracker (Lokasi)     |
                                      |  - AI Engine (Offline)  |
                                      |  - Sync (Offline Stub)  |
                                      +---------------------------+
                                              |
                                              v
                                      +---------------------------+
                                      |   SQLite (Penyimpanan   |
                                      |    Lokal di Android)    |
                                      +---------------------------+
```

## Fitur MVP (Offline)
1. **Splash Screen** — animasi sambutan saat pertama kali membuka aplikasi.
2. **Login / Register** — autentikasi lokal sederhana (email disimpan di SQLite).
3. **Dashboard** — statistik tugas (total, selesai, proses, terlambat) dan daftar kegiatan prioritas.
4. **Kalender Jadwal** — daftar tugas dengan tanggal jatuh tempo.
5. **Jobdesk & Progres** — daftar tugas yang dapat diubah statusnya (Todo → Done).
6. **Profil** — informasi pengguna, tombol absensi masuk, riwayat absensi.
7. **AI Lokal** — saran prioritas tugas otomatis, deteksi anomali absensi, ringkasan tugas.
8. **Pelacakan Lokasi** — catatan GPS lokal (haversine distance) untuk absensi berbasis lokasi.

## Teknologi
| Komponen | Teknologi | Keterangan |
|----------|-----------|------------|
| Logika inti | Rust 2021 | Pure Rust, tidak bergantung Android |
| Penyimpanan | SQLite (rusqlite bundled) | Lokal di perangkat, offline |
| Antarmuka | Kotlin + Android XML | ViewPager2 + Bottom Navigation |
| Jembatan | JNI (Java Native Interface) | Memanggil Rust dari Kotlin |
| AI | MockAIEngine (lokal) | Deterministik, tidak perlu server |
| Build | cargo-apk / Gradle + NDK | Untuk menghasilkan APK Android |

## Struktur Repositori
```
tasktrack_mvp/
├── Cargo.toml                  # Rust workspace
├── README.md                   # Panduan pengguna & developer (berkas ini)
├── DOCUMENTATION.md            # Dokumentasi sistematis setiap kode
├── BUILD.md                    # Instruksi build offline (langkah demi langkah)
├── AndroidManifest.xml         # Manifest aplikasi Android
├── settings.gradle             # Pengaturan modul Gradle
├── app/                        # Modul Android (Kotlin + Gradle)
│   ├── build.gradle
│   └── src/main/
│       ├── java/com/tasktrack/mvp/
│       │   ├── NativeBridge.kt     # Deklarasi JNI external
│       │   ├── SplashActivity.kt   # Layar sambutan + animasi
│       │   ├── LoginActivity.kt    # Login & register lokal
│       │   ├── MainActivity.kt     # Kontainer 4 halaman (ViewPager2)
│       │   ├── ui/
│       │   │   ├── dashboard/
│       │   │   ├── calendar/
│       │   │   ├── jobdesk/
│       │   │   └── profile/
│       │   └── storage/
│       └── res/
│           ├── layout/*.xml        # Tampilan layar
│           ├── anim/*.xml          # Animasi splash
│           ├── menu/*.xml          # Bottom navigation
│           └── values/*.xml        # String, style, array
└── crates/
    ├── core/                     # Logika bisnis murni (Rust)
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs              # Ekspor modul publik
    │       ├── models.rs           # Entitas data (User, Task, Task…)
    │       ├── repository.rs       # SQLite repository (lokal)
    │       ├── scheduler.rs        # Penjadwalan & prioritas
    │       ├── attendance.rs       # Absensi check-in/check-out
    │       ├── tracker.rs          # Pelacakan lokasi GPS
    │       ├── ai.rs               # AI Engine lokal (offline)
    │       └── sync.rs             # Sinkronisasi offline (stub)
    └── android/                  # JNI bridge untuk Android
        ├── Cargo.toml
        └── src/
            └── lib.rs              # Export native* untuk Kotlin
```

## Catatan Penting MVP
- **Tidak ada koneksi internet**: tidak ada HTTP client, tidak ada cloud sync, tidak ada API eksternal.
- **SQLite lokal**: semua data tersimpan di file SQLite di internal storage Android.
- **AI lokal**: `MockAIEngine` memberikan rekomendasi tanpa model machine learning eksternal.
- **Pengembangan**: verifikasi kompilasi dilakukan di mesin lokal dengan `cargo check` dan Android Studio.
