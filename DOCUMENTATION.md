# DOCUMENTATION.md — Dokumentasi Sistematis Setiap Kode (Bagian 1/3)

Berkas ini berisi dokumentasi terperinci untuk setiap file kode dalam proyek TaskTrack MVP. Dokumentasi disusun berdasarkan lapisan: **Rust Core** (logika bisnis), **Rust Android/JNI** (jembatan native), dan **Kotlin Android** (antarmuka pengguna). Setiap bagian mencakup tujuan, deskripsi fungsi/kelas, parameter, nilai kembalian, dan catatan implementasi.

---

## 1. Rust Core (`crates/core/`)

### 1.1 `Cargo.toml`
| Item | Nilai |
|------|-------|
| Paket | `tasktrack_core` |
| Edisi | Rust 2021 |
| Dependensi utama | `chrono`, `uuid`, `serde`, `serde_json`, `rusqlite` (opsional via fitur `sqlite`) |
| Fitur | `default = ["in-memory-repo"]`, `sqlite`, `in-memory-repo` |
| Tujuan | Mendefinisikan dependensi dan fitur kompilasi crate logika inti. |

### 1.2 `src/lib.rs`
**Tujuan**: Titik masuk publik crate `tasktrack_core`. Mengekspor semua modul dan tipe umum.

**Modul yang diekspor**:
- `models` — entitas data (User, Task, Team, Attendance, Schedule, LocationTrack, AISuggestion).
- `repository` — trait Repository + implementasi SQLite dan in-memory.
- `scheduler` — penjadwalan tugas, slot bebas, prioritas otomatis.
- `attendance` — absensi check-in/check-out dan status otomatis.
- `tracker` — pelacakan lokasi GPS dan perhitungan jarak haversine.
- `ai` — trait AIEngine + MockAIEngine (lokal, offline).
- `sync` — sinkronisasi offline-first (stub untuk masa depan).

**Re-export**: `Attendance`, `Task`, `User`, `Team`, `Schedule`, `TaskPriority`, `TaskStatus`, `Role`, `Repository`, `InMemoryRepository`, `SqliteRepository`.


### 1.3 `src/models.rs`
**Tujuan**: Mendefinisikan semua entitas data dan value object yang digunakan di seluruh aplikasi.

| Tipe | Jenis | Deskripsi |
|------|-------|-----------|
| `Id` | `type alias String` | Identifikasi unik untuk semua entitas. |
| `new_id()` | `fn` | Menghasilkan UUID v4 sebagai string. |
| `Role` | `enum` | `Admin`, `Manager`, `Member`. |
| `User` | `struct` | Pengguna sistem (id, nama, email, role, aktif, dll). |
| `Team` | `struct` | Tim kerja dengan daftar anggota dan pemilik. |
| `Task` | `struct` | Tugas/kegiatan (judul, prioritas, status, tenggat waktu, pemilik, assignee). |
| `TaskStatus` | `enum` | `Todo`, `InProgress`, `Review`, `Done`, `Cancelled`. |
| `TaskPriority` | `enum` | `Low`, `Medium`, `High`, `Urgent`. |
| `TaskAssignment` | `struct` | Rekaman pembagian tugas ke user tertentu. |
| `Schedule` | `struct` | Jadwal kegiatan (waktu mulai/selesai, user, tugas terkait, pengingat). |
| `ScheduleRecurrence` | `enum` | `None`, `Daily`, `Weekly`, `Monthly`. |
| `ScheduleSlot` | `struct` | Slot waktu yang tersedia untuk saran jadwal. |
| `Attendance` | `struct` | Rekaman absensi (check-in, check-out, lokasi, metode, status). |
| `AttendanceMethod` | `enum` | `Gps`, `Qr`, `Face`, `Manual`. |
| `AttendanceStatus` | `enum` | `Present`, `Late`, `Absent`, `HalfDay`. |
| `LocationTrack` | `struct` | Titik lokasi GPS (latitude, longitude, akurasi, timestamp). |
| `AISuggestion` | `struct` | Saran dari AI (jenis, payload JSON, confidence). |
| `AIKind` | `enum` | `TaskPriority`, `ScheduleSuggestion`, `AttendanceAnomaly`, `WorkloadBalance`, `Summary`. |

**Metode penting**:
- `User::new(nama, email, role)` — membuat user baru dengan id otomatis.
- `Team::new(nama, owner_id)` — membuat tim dengan owner sebagai anggota pertama.
- `Task::new(judul, creator_id, prioritas, due_date)` — membuat tugas baru dengan status `Todo`.
- `Task::is_overdue()` — mengembalikan `true` jika tenggat waktu telah lewat dan status bukan `Done`.
