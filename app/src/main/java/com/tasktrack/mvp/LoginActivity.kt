package com.tasktrack.mvp

import android.content.Context
import android.content.Intent
import android.content.SharedPreferences
import android.os.Bundle
import android.view.View
import android.widget.Button
import android.widget.EditText
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity

/**
 * LoginActivity
 *
 * Halaman login dan pendaftaran pengguna.
 * Autentikasi dilakukan secara lokal melalui JNI ke Rust (nativeLogin).
 * Sesi login disimpan di SharedPreferences ("tasktrack_prefs").
 *
 * Elemen UI:
 * - login_email: EditText untuk email
 * - login_password: EditText untuk password
 * - login_btn: tombol masuk
 * - login_register_btn: tombol daftar akun baru
 * - login_status: TextView untuk pesan status
 */
class LoginActivity : AppCompatActivity() {

    private lateinit var emailInput: EditText
    private lateinit var passwordInput: EditText
    private lateinit var loginBtn: Button
    private lateinit var registerBtn: Button
    private lateinit var statusText: TextView
    private lateinit var prefs: SharedPreferences

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_login)

        emailInput = findViewById(R.id.login_email)
        passwordInput = findViewById(R.id.login_password)
        loginBtn = findViewById(R.id.login_btn)
        registerBtn = findViewById(R.id.login_register_btn)
        statusText = findViewById(R.id.login_status)

        prefs = getSharedPreferences("tasktrack_prefs", Context.MODE_PRIVATE)

        // Jika sudah login, langsung ke main
        val savedUserId = prefs.getString("user_id", null)
        if (savedUserId != null) {
            goToMain(savedUserId)
        }

        loginBtn.setOnClickListener {
            val email = emailInput.text.toString().trim()
            val password = passwordInput.text.toString().trim()
            if (email.isEmpty() || password.isEmpty()) {
                statusText.text = "Email dan password wajib diisi"
                return@setOnClickListener
            }
            statusText.text = "Memproses login..."
            val result = NativeBridge.nativeLogin(email, password)
            handleLoginResult(result)
        }

        registerBtn.setOnClickListener {
            val email = emailInput.text.toString().trim()
            val name = if (email.isNotEmpty()) email.substringBefore("@") else "Pengguna"
            val id = NativeBridge.nativeCreateUser(name, email, "member")
            statusText.text = "Akun dibuat: $id. Silakan login."
            Toast.makeText(this, "Akun terdaftar ($id)", Toast.LENGTH_SHORT).show()
        }
    }

    private fun handleLoginResult(json: String) {
        try {
            val obj = org.json.JSONObject(json)
            if (obj.has("error")) {
                statusText.text = "Login gagal: ${obj.getString("error")}"
                return
            }
            val userId = obj.getString("userId")
            val name = obj.optString("name", "Pengguna")
            val role = obj.optString("role", "Member")

            prefs.edit()
                .putString("user_id", userId)
                .putString("user_name", name)
                .putString("user_role", role)
                .apply()

            statusText.text = "Selamat datang, $name ($role)"
            goToMain(userId)
        } catch (e: Exception) {
            statusText.text = "Format respons tidak valid: ${e.message}"
        }
    }

    private fun goToMain(userId: String) {
        val intent = Intent(this, MainActivity::class.java).apply {
            putExtra("user_id", userId)
            putExtra("user_name", prefs.getString("user_name", "Pengguna"))
            putExtra("user_role", prefs.getString("user_role", "Member"))
        }
        startActivity(intent)
        finish()
        overridePendingTransition(android.R.anim.fade_in, android.R.anim.fade_out)
    }
}
