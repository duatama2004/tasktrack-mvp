# BUILD.md — Instruksi Build TaskTrack MVP (Offline)

Berkas ini berisi langkah-langkah build aplikasi TaskTrack MVP untuk Android menggunakan Rust dan Kotlin. Semua proses dapat dilakukan tanpa koneksi internet setelah dependensi awal diunduh.

## Prasyarat

| Alat | Versi | Keterangan |
|------|-------|------------|
| Rust toolchain | stable | `rustup` |
| Target Android | aarch64, armv7, x86_64 | `rustup target add ...` |
| Android NDK | r25+ | Via Android Studio SDK Manager |
| cargo-apk | opsional | `cargo install cargo-apk` |
| JDK | 17 | Untuk Gradle |
| Android SDK | API 34 | compileSdk 34 |

## 1. Konfigurasi Rust Target Android

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
```

## 2. Build Rust Core (verifikasi kompilasi)

```bash
cd /config/workspace/tasktrack_mvp

# Cek kompilasi tanpa menghasilkan binary
cargo check -p tasktrack_core

# Jalankan unit test (semua offline)
cargo test -p tasktrack_core
```

## 3. Build Native Library untuk Android (per ABI)

```bash
cargo build --release --target aarch64-linux-android  -p tasktrack_android
cargo build --release --target armv7-linux-androideabi -p tasktrack_android
cargo build --release --target x86_64-linux-android   -p tasktrack_android
```

Hasil `.so` akan berada di:
- `target/aarch64-linux-android/release/libtasktrack_android.so`
- `target/armv7-linux-androideabi/release/libtasktrack_android.so`
- `target/x86_64-linux-android/release/libtasktrack_android.so`

## 4. Salin .so ke Modul Android

```bash
mkdir -p app/src/main/jniLibs/arm64-v8a
mkdir -p app/src/main/jniLibs/armeabi-v7a
mkdir -p app/src/main/jniLibs/x86_64

cp target/aarch64-linux-android/release/libtasktrack_android.so app/src/main/jniLibs/arm64-v8a/
cp target/armv7-linux-androideabi/release/libtasktrack_android.so app/src/main/jniLibs/armeabi-v7a/
cp target/x86_64-linux-android/release/libtasktrack_android.so app/src/main/jniLibs/x86_64/
```

## 5. Build APK dengan Android Studio / Gradle

1. Buka folder `tasktrack_mvp` di Android Studio.
2. Pastikan `ANDROID_HOME` dan `NDK_HOME` terdefinisi:
   ```bash
   export ANDROID_HOME=$HOME/Android/Sdk
   export NDK_HOME=$ANDROID_HOME/ndk/<versi>
   ```
3. Build → Make Project.
4. Run pada emulator atau perangkat Android (API 24+).

## 6. Opsi Alternatif: cargo-apk (Tanpa Gradle)

```bash
cargo install cargo-apk
cargo apk build --release --target aarch64-linux-android -p tasktrack_android
```

Hasil APK akan dihasilkan langsung tanpa perlu Android Studio.

## 7. Verifikasi Offline

- Tidak ada pemanggilan HTTP dalam kode Rust atau Kotlin.
- Semua data disimpan di SQLite lokal (via `rusqlite` bundled) atau in-memory.
- AI menggunakan `MockAIEngine` deterministik tanpa model eksternal.
- Sinkronisasi (`OfflineSyncEngine`) adalah stub tanpa jaringan.

## 8. Struktur Output

```
tasktrack_mvp/
├── app/build/outputs/apk/               # APK hasil build Gradle
├── app/src/main/jniLibs/<abi>/          # .so native Rust
└── target/<target>/release/libtasktrack_android.so
```

## Troubleshooting

| Masalah | Solusi |
|---------|--------|
| `libtasktrack_android.so` tidak ditemukan | Jalankan `cargo build --release` per ABI terlebih dahulu |
| JNI `UnsatisfiedLinkError` | Pastikan nama package di Kotlin (`com.tasktrack.mvp`) cocok dengan nama fungsi JNI (`Java_com_tasktrack_mvp_...`) |
| Gradle sync gagal | Periksa koneksi ke repository Maven (hanya saat pertama kali unduh dependensi) |