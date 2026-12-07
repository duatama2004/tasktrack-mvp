package com.tasktrack.mvp

import android.os.Bundle
import android.view.MenuItem
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import com.google.android.material.bottomnavigation.BottomNavigationView
import com.tasktrack.mvp.ui.main.MainPagerAdapter

/**
 * MainActivity
 *
 * Kontainer utama setelah login. Menggunakan ViewPager2 + BottomNavigationView
 * dengan 4 halaman:
 *  0. Dashboard   - statistik prioritas kegiatan
 *  1. Kalender    - jadwal tugas
 *  2. Jobdesk     - progres tugas
 *  3. Profil      - info pengguna & absensi
 *
 * Terima data user dari intent login (user_id, user_name, user_role).
 */
class MainActivity : AppCompatActivity() {

    private lateinit var bottomNav: BottomNavigationView
    private lateinit var welcomeText: TextView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)

        val userId = intent.getStringExtra("user_id") ?: ""
        val userName = intent.getStringExtra("user_name") ?: "Pengguna"
        val userRole = intent.getStringExtra("user_role") ?: "Member"

        welcomeText = findViewById(R.id.main_welcome)
        welcomeText.text = "Halo, $userName ($userRole)"

        bottomNav = findViewById(R.id.main_bottom_nav)
        val viewPager = findViewById<androidx.viewpager2.widget.ViewPager2>(R.id.main_view_pager)

        val adapter = MainPagerAdapter(this)
        viewPager.adapter = adapter

        bottomNav.setOnItemSelectedListener { item ->
            when (item.itemId) {
                R.id.nav_dashboard -> viewPager.currentItem = 0
                R.id.nav_calendar -> viewPager.currentItem = 1
                R.id.nav_jobdesk -> viewPager.currentItem = 2
                R.id.nav_profile -> viewPager.currentItem = 3
                else -> false
            }
            true
        }

        viewPager.registerOnPageChangeCallback(object :
            androidx.viewpager2.widget.ViewPager2.OnPageChangeCallback() {
            override fun onPageSelected(position: Int) {
                when (position) {
                    0 -> bottomNav.selectedItemId = R.id.nav_dashboard
                    1 -> bottomNav.selectedItemId = R.id.nav_calendar
                    2 -> bottomNav.selectedItemId = R.id.nav_jobdesk
                    3 -> bottomNav.selectedItemId = R.id.nav_profile
                }
                super.onPageSelected(position)
            }
        })
    }

    override fun onOptionsItemSelected(item: MenuItem): Boolean {
        return super.onOptionsItemSelected(item)
    }
}
