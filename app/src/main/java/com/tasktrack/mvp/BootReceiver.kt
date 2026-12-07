package com.tasktrack.mvp

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/**
 * BootReceiver
 *
 * Penerima broadcast yang memulai LocationTrackingService saat perangkat
 * menyala (BOOT_COMPLETED).
 */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent?) {
        if (intent?.action == Intent.ACTION_BOOT_COMPLETED) {
            val svc = Intent(context, LocationTrackingService::class.java)
            context.startService(svc)
        }
    }
}