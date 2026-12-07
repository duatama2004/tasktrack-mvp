package com.tasktrack.mvp.ui.dashboard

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
 * DashboardFragment
 *
 * Halaman pertama: menampilkan statistik prioritas kegiatan dan daftar tugas.
 *
 * Statistik yang ditampilkan:
 * - Total tugas
 * - Tugas selesai (Done)
 * - Tugas dalam proses (InProgress)
 * - Tugas terlambat (overdue)
 *
 * Data diambil dari Rust via:
 * - nativeDashboardStats(userId) -> JSON statistik
 * - nativeListTasks() -> JSON array tugas
 */
class DashboardFragment : Fragment() {

    private lateinit var statsTotal: TextView
    private lateinit var statsDone: TextView
    private lateinit var statsInProgress: TextView
    private lateinit var statsOverdue: TextView
    private lateinit var taskList: RecyclerView
    private lateinit var emptyText: TextView

    private val userId: String
        get() = requireActivity().intent.getStringExtra("user_id") ?: ""

    override fun onCreateView(
        inflater: LayoutInflater,
        container: ViewGroup?,
        savedInstanceState: Bundle?
    ): View {
        return inflater.inflate(R.layout.fragment_dashboard, container, false)
    }

    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        super.onViewCreated(view, savedInstanceState)

        statsTotal = view.findViewById(R.id.dash_stat_total)
        statsDone = view.findViewById(R.id.dash_stat_done)
        statsInProgress = view.findViewById(R.id.dash_stat_inprogress)
        statsOverdue = view.findViewById(R.id.dash_stat_overdue)
        taskList = view.findViewById(R.id.dash_task_list)
        emptyText = view.findViewById(R.id.dash_empty)

        taskList.layoutManager = LinearLayoutManager(requireContext())
        taskList.adapter = TaskAdapter(emptyList())

        loadStats()
        loadTasks()
    }

    private fun loadStats() {
        val json = NativeBridge.nativeDashboardStats(userId)
        try {
            val obj = JSONObject(json)
            statsTotal.text = "Total: ${obj.getInt("total")}"
            statsDone.text = "Selesai: ${obj.getInt("done")}"
            statsInProgress.text = "Proses: ${obj.getInt("inProgress")}"
            statsOverdue.text = "Terlambat: ${obj.getInt("overdue")}"
        } catch (e: Exception) {
            statsTotal.text = "Total: -"
            statsDone.text = "Selesai: -"
            statsInProgress.text = "Proses: -"
            statsOverdue.text = "Terlambat: -"
        }
    }

    private fun loadTasks() {
        val json = NativeBridge.nativeListTasks()
        val tasks = mutableListOf<TaskItem>()
        try {
            val arr = JSONArray(json)
            for (i in 0 until arr.length()) {
                val o = arr.getJSONObject(i)
                tasks.add(TaskItem(
                    id = o.getString("id"),
                    title = o.optString("title", "-"),
                    status = o.optString("status", "Todo"),
                    priority = o.optString("priority", "Medium"),
                    dueDate = o.optString("due_date", "-")
                ))
            }
        } catch (e: Exception) {
            // Abaikan kesalahan parsing
        }

        taskList.adapter = TaskAdapter(tasks)
        emptyText.visibility = if (tasks.isEmpty()) View.VISIBLE else View.GONE
    }

    // --- Model internal ---
    data class TaskItem(
        val id: String,
        val title: String,
        val status: String,
        val priority: String,
        val dueDate: String
    )

    // --- Adapter ---
    inner class TaskAdapter(private val items: List<TaskItem>) :
        RecyclerView.Adapter<TaskAdapter.ViewHolder>() {

        inner class ViewHolder(v: View) : RecyclerView.ViewHolder(v) {
            val title: TextView = v.findViewById(R.id.task_item_title)
            val status: TextView = v.findViewById(R.id.task_item_status)
            val priority: TextView = v.findViewById(R.id.task_item_priority)
            val dueDate: TextView = v.findViewById(R.id.task_item_due)
        }

        override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): ViewHolder {
            val v = LayoutInflater.from(parent.context).inflate(R.layout.item_task, parent, false)
            return ViewHolder(v)
        }

        override fun onBindViewHolder(holder: ViewHolder, position: Int) {
            val item = items[position]
            holder.title.text = item.title
            holder.status.text = "Status: ${item.status}"
            holder.priority.text = "Prioritas: ${item.priority}"
            holder.dueDate.text = "Tempo: ${item.dueDate}"

            // Warna prioritas
            holder.priority.setTextColor(when (item.priority) {
                "Urgent" -> android.graphics.Color.RED
                "High" -> android.graphics.Color.parseColor("#EF6C00")
                "Medium" -> android.graphics.Color.parseColor("#CA8A00")
                else -> android.graphics.Color.parseColor("#15803d")
            })
        }

        override fun getItemCount(): Int = items.size
    }
}
