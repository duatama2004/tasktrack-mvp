package com.tasktrack.mvp

import android.content.Intent
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.view.animation.Animation
import android.view.animation.AnimationUtils
import android.widget.ImageView
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity

/**
 * SplashScreenActivity
 *
 * Layar pertama yang ditampilkan saat aplikasi dibuka.
 * Menampilkan animasi sambutan (fade-in + scale-up) selama 2.500 ms,
 * lalu pindah ke LoginActivity.
 *
 * Animasi:
 * - logo: scale_up (skala 0.5 -> 1.0 + fade)
 * - appName: fade_in
 * - tagline: fade_in
 *
 * nativeInit() dipanggil di latar belakang selama splash ditampilkan.
 */
class SplashScreenActivity : AppCompatActivity() {

    private lateinit var logo: ImageView
    private lateinit var appName: TextView
    private lateinit var tagline: TextView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_splash)

        logo = findViewById(R.id.splash_logo)
        appName = findViewById(R.id.splash_app_name)
        tagline = findViewById(R.id.splash_tagline)

        val fadeIn: Animation = AnimationUtils.loadAnimation(this, R.anim.fade_in)
        val scaleUp: Animation = AnimationUtils.loadAnimation(this, R.anim.scale_up)

        logo.startAnimation(scaleUp)
        appName.startAnimation(fadeIn)
        tagline.startAnimation(fadeIn)

        // Inisialisasi native state di latar belakang
        NativeBridge.nativeInit()

        // Pindah ke Login setelah 2.5 detik
        Handler(Looper.getMainLooper()).postDelayed({
            val intent = Intent(this, LoginActivity::class.java)
            startActivity(intent)
            finish()
            overridePendingTransition(android.R.anim.fade_in, android.R.anim.fade_out)
        }, 2500)
    }
}
