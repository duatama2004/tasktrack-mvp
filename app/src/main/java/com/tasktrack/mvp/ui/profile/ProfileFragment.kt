package com.tasktrack.mvp.ui.profile

import android.content.Context
import android.content.SharedPreferences
import android.os.Bundle
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.Button
import android.widget.TextView
import androidx.fragment.app.Fragment
import androidx.recyclerview.widget.LinearLayoutManager
import androidx.recyclerview.widget.RecyclerView
import com.tasktrack.mvp.NativeBridge
import com.tasktrack.mvp.R
import org.json.JSONArray
import org.json.JSONObject

/**
 * ProfileFragment
 *
 * Halaman keempat: informasi profil pengguna dan absensi.
 *
 * Fitur:
 * - Menampilkan nama dan role dari SharedPreferences.
 * - Tombol "Absensi Masuk (Hari Ini)" yang memanggil nativeCheckIn.
 * - RecyclerView riwayat absensi dari nativeListAttendance(userId).
 */
class ProfileFragment : Fragment() {

    private lateinit var nameText: TextView
    private lateinit var roleText: TextView
    private lateinit var attendanceList: RecyclerView
    private lateinit var checkInBtn: Button

    private val userId: String
        get() = requireActivity().intent.getStringExtra("user_id") ?: ""

    override fun onCreateView(
        inflater: LayoutInflater,
        container: ViewGroup?,
        savedInstanceState: Bundle?
    ): View {
        return inflater.inflate(R.layout.fragment_profile, container, false)
    }

    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        super.onViewCreated(view, savedInstanceState)

        nameText = view.findViewById(R.id.profile_name)
        roleText = view.findViewById(R.id.profile_role)
        attendanceList = view.findViewById(R.id.profile_attendance_list)
        checkInBtn = view.findViewById(R.id.profile_checkin_btn)

        attendanceList.layoutManager = LinearLayoutManager(requireContext())
        attendanceList.adapter = AttendanceAdapter(emptyList())

        // Tampilkan profil dari SharedPreferences
        val prefs: SharedPreferences = requireContext().getSharedPreferences(
            "tasktrack_prefs",
            Context.MODE_PRIVATE
        )
        nameText.text = prefs.getString("user_name", "Pengguna")
        roleText.text = prefs.getString("user_role", "Member")

        checkInBtn.setOnClickListener {
            val today = java.time.LocalDate.now().toString()
            val res = NativeBridge.nativeCheckIn(userId, today)
            try {
                val obj = JSONObject(res)
                if (obj.has("error")) {
                    nameText.text = "Check-in gagal: ${obj.getString("error")}"
                } else {
                    nameText.text = "Check-in berhasil!"
                    loadAttendance()
                }
            } catch (e: Exception) {
                nameText.text = "Respons check-in: $res"
            }
        }

        loadAttendance()
    }

    private fun loadAttendance() {
        val json = NativeBridge.nativeListAttendance(userId)
        val items = mutableListOf<AttendanceItem>()
        try {
            val arr = JSONArray(json)
            for (i in 0 until arr.length()) {
                val o = arr.getJSONObject(i)
                items.add(AttendanceItem(
                    date = o.optString("date", "-"),
                    checkIn = o.optString("check_in", "-"),
                    checkOut = o.optString("check_out", "-"),
                    status = o.optString("status", "-")
                ))
            }
        } catch (e: Exception) {}

        attendanceList.adapter = AttendanceAdapter(items)
    }

    // --- Model internal ---
    data class AttendanceItem(
        val date: String,
        val checkIn: String,
        val checkOut: String,
        val status: String
    )

    // --- Adapter ---
    inner class AttendanceAdapter(private val items: List<AttendanceItem>) :
        RecyclerView.Adapter<AttendanceAdapter.ViewHolder>() {

        inner class ViewHolder(v: View) : RecyclerView.ViewHolder(v) {
            val date: TextView = v.findViewById(R.id.att_item_date)
            val checkIn: TextView = v.findViewById(R.id.att_item_checkin)
            val checkOut: TextView = v.findViewById(R.id.att_item_checkout)
            val status: TextView = v.findViewById(R.id.att_item_status)
        }

        override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): ViewHolder {
            val v = LayoutInflater.from(parent.context).inflate(R.layout.item_attendance, parent, false)
            return ViewHolder(v)
        }

        override fun onBindViewHolder(holder: ViewHolder, position: Int) {
            val item = items[position]
            holder.date.text = item.date
            holder.checkIn.text = "Masuk: ${item.checkIn}"
            holder.checkOut.text = "Keluar: ${item.checkOut}"
            holder.status.text = "Status: ${item.status}"
        }

        override fun getItemCount(): Int = items.size
    }
}
