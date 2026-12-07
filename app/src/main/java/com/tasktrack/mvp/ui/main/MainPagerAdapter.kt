package com.tasktrack.mvp.ui.main

import androidx.fragment.app.Fragment
import androidx.viewpager2.adapter.FragmentStateAdapter
import com.tasktrack.mvp.ui.calendar.CalendarFragment
import com.tasktrack.mvp.ui.dashboard.DashboardFragment
import com.tasktrack.mvp.ui.jobdesk.JobdeskFragment
import com.tasktrack.mvp.ui.profile.ProfileFragment

/**
 * MainPagerAdapter
 *
 * Adapter FragmentStateAdapter untuk ViewPager2.
 * Menyediakan 4 fragment dalam urutan tetap:
 *   0. DashboardFragment
 *   1. CalendarFragment
 *   2. JobdeskFragment
 *   3. ProfileFragment
 */
class MainPagerAdapter(fragment: Fragment) : FragmentStateAdapter(fragment) {

    override fun createFragment(position: Int): Fragment {
        return when (position) {
            0 -> DashboardFragment()
            1 -> CalendarFragment()
            2 -> JobdeskFragment()
            else -> ProfileFragment()
        }
    }

    override fun getItemCount(): Int = 4
}
