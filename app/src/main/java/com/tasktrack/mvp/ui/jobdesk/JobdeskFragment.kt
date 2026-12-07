package com.tasktrack.mvp.ui.jobdesk

import android.os.Bundle
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.Spinner
import android.widget.TextView
import androidx.fragment.app.Fragment
import androidx.recyclerview.widget.LinearLayoutManager
import androidx.recyclerview.widget.RecyclerView
import com.tasktrack.mvp.NativeBridge
import com.tasktrack.mvp.R
import org.json.JSONArray
import org.json.JSONObject

/**
 * JobdeskFragment
 *
 * Halaman ketiga: manajemen jobdesk dan progres tugas.
 * Pengguna dapat mengubah status tugas melalui Spinner dan tombol Simpan.
 *
 * Status yang tersedia: Todo, InProgress, Review, Done, Cancelled.
 *
 * Perubahan status dikirim ke Rust via nativeSetTaskStatus(taskId, status).
 */
class JobdeskFragment : Fragment() {

    private lateinit var jobdeskList: RecyclerView
    private lateinit var emptyText: TextView

    override fun onCreateView(
        inflater: LayoutInflater,
        container: ViewGroup?,
        savedInstanceState: Bundle?
    ): View {
        return inflater.inflate(R.layout.fragment_jobdesk, container, false)
    }

    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        super.onViewCreated(view, savedInstanceState)

        jobdeskList = view.findViewById(R.id.jobdesk_list)
        emptyText = view.findViewById(R.id.jobdesk_empty)

        jobdeskList.layoutManager = LinearLayoutManager(requireContext())
        jobdeskList.adapter = JobdeskAdapter(emptyList())

        loadJobdesk()
    }

    private fun loadJobdesk() {
        val json = NativeBridge.nativeListTasks()
        val items = mutableListOf<JobItem>()
        try {
            val arr = JSONArray(json)
            for (i in 0 until arr.length()) {
                val o = arr.getJSONObject(i)
                items.add(JobItem(
                    id = o.getString("id"),
                    title = o.optString("title", "-"),
                    status = o.optString("status", "Todo"),
                    assigneeId = o.optString("assignee_id", "-")
                ))
            }
        } catch (e: Exception) {}

        jobdeskList.adapter = JobdeskAdapter(items)
        emptyText.visibility = if (items.isEmpty()) View.VISIBLE else View.GONE
    }

    // --- Model internal ---
    data class JobItem(val id: String, val title: String, val status: String, val assigneeId: String)

    // --- Adapter ---
    inner class JobdeskAdapter(private var items: List<JobItem>) :
        RecyclerView.Adapter<JobdeskAdapter.ViewHolder>() {

        inner class ViewHolder(v: View) : RecyclerView.ViewHolder(v) {
            val title: TextView = v.findViewById(R.id.job_item_title)
            val statusSpinner: Spinner = v.findViewById(R.id.job_item_status_spinner)
            val updateBtn: Button = v.findViewById(R.id.job_item_update_btn)
        }

        override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): ViewHolder {
            val v = LayoutInflater.from(parent.context).inflate(R.layout.item_jobdesk, parent, false)
            return ViewHolder(v)
        }

        override fun onBindViewHolder(holder: ViewHolder, position: Int) {
            val item = items[position]
            holder.title.text = item.title

            val statuses = arrayOf("Todo", "InProgress", "Review", "Done", "Cancelled")
            val adapter = ArrayAdapter(
                requireContext(),
                android.R.layout.simple_spinner_item,
                statuses
            )
            adapter.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item)
            holder.statusSpinner.adapter = adapter
            holder.statusSpinner.setSelection(statuses.indexOf(item.status))

            holder.updateBtn.setOnClickListener {
                val newStatus = holder.statusSpinner.selectedItem.toString()
                NativeBridge.nativeSetTaskStatus(item.id, newStatus)
                // Perbarui tampilan secara lokal
                val idx = items.indexOfFirst { it.id == item.id }
                if (idx >= 0) {
                    val updated = items.toMutableList()
                    updated[idx] = JobItem(item.id, item.title, newStatus, item.assigneeId)
                    items = updated
                    notifyItemChanged(idx)
                }
            }
        }

        override fun getItemCount(): Int = items.size
    }
}
