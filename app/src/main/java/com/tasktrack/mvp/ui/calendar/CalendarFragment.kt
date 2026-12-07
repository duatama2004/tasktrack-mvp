package com.tasktrack.mvp.ui.calendar

import android.os.Bundle
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.TextView
import androidx.fragment.app.Fragment
import androidx.recyclerview.widget.LinearLayoutManager
import androidx.recyclerview.widget.RecyclerView
import com.tasktrack.mvp.NativeBridge
import com.tasktrack.mvp.R
import org.json.JSONArray
import org.json.JSONObject

/**
 * CalendarFragment
 *
 * Halaman kedua: menampilkan daftar jadwal tugas dengan tanggal jatuh tempo.
 *
 * Data diambil dari Rust via nativeListTasks() -> JSON array tugas.
 * Setiap item menampilkan judul, tanggal jatuh tempo, dan status.
 */
class CalendarFragment : Fragment() {

    private lateinit var scheduleList: RecyclerView
    private lateinit var emptyText: TextView

    override fun onCreateView(
        inflater: LayoutInflater,
        container: ViewGroup?,
        savedInstanceState: Bundle?
    ): View {
        return inflater.inflate(R.layout.fragment_calendar, container, false)
    }

    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        super.onViewCreated(view, savedInstanceState)

        scheduleList = view.findViewById(R.id.cal_list)
        emptyText = view.findViewById(R.id.cal_empty)

        scheduleList.layoutManager = LinearLayoutManager(requireContext())
        scheduleList.adapter = ScheduleAdapter(emptyList())

        loadSchedule()
    }

    private fun loadSchedule() {
        val json = NativeBridge.nativeListTasks()
        val items = mutableListOf<ScheduleItem>()
        try {
            val arr = JSONArray(json)
            for (i in 0 until arr.length()) {
                val o = arr.getJSONObject(i)
                items.add(ScheduleItem(
                    title = o.optString("title", "-"),
                    dueDate = o.optString("due_date", "-"),
                    status = o.optString("status", "Todo")
                ))
            }
        } catch (e: Exception) {}

        scheduleList.adapter = ScheduleAdapter(items)
        emptyText.visibility = if (items.isEmpty()) View.VISIBLE else View.GONE
    }

    // --- Model internal ---
    data class ScheduleItem(val title: String, val dueDate: String, val status: String)

    // --- Adapter ---
    inner class ScheduleAdapter(private val items: List<ScheduleItem>) :
        RecyclerView.Adapter<ScheduleAdapter.ViewHolder>() {

        inner class ViewHolder(v: View) : RecyclerView.ViewHolder(v) {
            val title: TextView = v.findViewById(R.id.cal_item_title)
            val dueDate: TextView = v.findViewById(R.id.cal_item_due)
            val status: TextView = v.findViewById(R.id.cal_item_status)
        }

        override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): ViewHolder {
            val v = LayoutInflater.from(parent.context).inflate(R.layout.item_schedule, parent, false)
            return ViewHolder(v)
        }

        override fun onBindViewHolder(holder: ViewHolder, position: Int) {
            val item = items[position]
            holder.title.text = item.title
            holder.dueDate.text = "Tanggal: ${item.dueDate}"
            holder.status.text = "Status: ${item.status}"
        }

        override fun getItemCount(): Int = items.size
    }
}
