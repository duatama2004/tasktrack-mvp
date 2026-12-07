package com.tasktrack.mvp

import android.app.Service
import android.content.Intent
import android.os.IBinder
import androidx.core.app.ServiceCompat

/**
 * LocationTrackingService
 *
 * Layanan latar belakang untuk pelacakan lokasi (foreground service).
 * Dalam MVP, layanan ini dideklarasikan namun implementasi pelacakan
 * sebenarnya dapat ditambahkan nanti melalui FusedLocationProviderClient.
 */
class LocationTrackingService : Service() {

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        ServiceCompat.startForegroundService(
            this,
            Intent(this, LocationTrackingService::class.java)
        )
        return START_STICKY
    }

    override fun onBind(intent: Intent?): IBinder? = null
}