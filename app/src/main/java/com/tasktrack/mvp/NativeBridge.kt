package com.tasktrack.mvp

/**
 * Jembatan JNI ke logika Rust (tasktrack_android / tasktrack_core).
 * Semua fungsi `external fun` diimplementasikan di crates/android/src/lib.rs
 * dengan nama `Java_com_tasktrack_mvp_TaskTrackNative_native*`.
 *
 * Library native dimuat saat objek pertama kali diakses melalui init block.
 */
object NativeBridge {
    companion object {
        init {
            System.loadLibrary("tasktrack_android")
        }
    }

    // Inisialisasi state native
    external fun nativeInit(): Unit

    // Auth / user
    external fun nativeLogin(email: String, password: String): String      // JSON {userId, name, role} atau {error}
    external fun nativeCreateUser(name: String, email: String, role: String): String  // ID user

    // Task
    external fun nativeCreateTask(title: String, creatorId: String, priority: String, dueDate: String): String  // JSON task
    external fun nativeListTasks(): String                                 // JSON array task
    external fun nativeAssignTask(taskId: String, userId: String): String  // taskId
    external fun nativeSetTaskStatus(taskId: String, status: String): String  // JSON task terbaru

    // Attendance
    external fun nativeCheckIn(userId: String, date: String): String       // JSON absensi
    external fun nativeCheckOut(attendanceId: String): String              // JSON absensi
    external fun nativeListAttendance(userId: String): String              // JSON array absensi

    // AI
    external fun nativeSuggestPriority(taskJson: String): String           // prioritas string
    external fun nativeSummary(): String                                   // ringkasan teks

    // Dashboard stats
    external fun nativeDashboardStats(userId: String): String              // JSON {total, done, inProgress, overdue}
}
