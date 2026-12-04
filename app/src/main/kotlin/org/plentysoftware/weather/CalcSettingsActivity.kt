package org.plentysoftware.weather

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.settings.SettingsPage
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection
import org.plentysoftware.settings.SharedPages
import org.plentysoftware.ui.PlentyDialogs
import org.fossify.commons.extensions.toast

/** Plenty Weather's settings: the same pages as every Plenty app, with the calculator's own first. */
class CalcSettingsActivity : CalcBaseActivity() {
    private lateinit var screen: PlentySettingsScreen
    private val prefs by lazy { CalcPrefs(this) }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        screen = PlentySettingsScreen(this, ::page) { row -> if (SharedPages.changesLook(row, this)) recreate() }
        screen.onCreate()
    }

    override fun onResume() {
        super.onResume()
        screen.onResume()
    }

    private fun s(id: Int) = getString(id)

    private fun page(id: String): SettingsPage? = when (id) {
        PlentySettingsScreen.MAIN -> main()
        CALCULATOR -> calculator()
        ABOUT -> about()
        else -> SharedPages.shared(this, id) { screen.draw() }
    }

    private fun main(): SettingsPage {
        SharedPages.issuesUrl = "$REPO/issues"
        return SharedPages.main(
            context = this,
            icon = R.drawable.calc_ic_calc,
            description = s(R.string.calc_settings_desc),
            appSections = listOf(
                SettingsSection(
                    s(R.string.calc_section), listOf(
                        SettingsRow.Page(s(R.string.calc_page), R.drawable.calc_ic_calc, CALCULATOR, summary = {
                            s(if (prefs.degrees) R.string.calc_degrees else R.string.calc_radians)
                        }),
                    )
                ),
            ),
            // no reminders or alerts: the Notifications section (and Android's notification settings) isn't shown
            notifications = false,
            connect = false,
            bin = false,
            helpUrl = "$REPO#readme",
            aboutPage = ABOUT,
        )
    }

    private fun calculator() = SettingsPage(
        CALCULATOR, s(R.string.calc_page), R.drawable.calc_ic_calc, s(R.string.calc_page_desc), listOf(
            SettingsSection(
                s(R.string.calc_section_numbers), listOf(
                    SettingsRow.Choice(
                        s(R.string.calc_angles), s(R.string.calc_angles_info),
                        options = { listOf(true to s(R.string.calc_degrees), false to s(R.string.calc_radians)) },
                        get = { prefs.degrees }, set = { prefs.degrees = it },
                    ),
                    SettingsRow.Choice(
                        s(R.string.calc_places), s(R.string.calc_places_info),
                        options = { listOf(-1 to s(R.string.calc_places_auto)) + listOf(0, 2, 4, 6, 8, 10).map { it to it.toString() } },
                        get = { prefs.places }, set = { prefs.places = it },
                    ),
                    SettingsRow.Toggle(s(R.string.calc_grouping), s(R.string.calc_grouping_info), get = { prefs.grouping }, set = { prefs.grouping = it }),
                )
            ),
            SettingsSection(
                s(R.string.calc_section_keys), listOf(
                    SettingsRow.Toggle(s(R.string.calc_vibrate), s(R.string.calc_vibrate_info), get = { prefs.vibrate }, set = { prefs.vibrate = it }),
                    SettingsRow.Toggle(s(R.string.calc_sci_open), s(R.string.calc_sci_open_info), get = { prefs.scientific }, set = { prefs.scientific = it }),
                )
            ),
            SettingsSection(
                s(R.string.calc_history), listOf(
                    SettingsRow.Toggle(s(R.string.calc_keep_history), s(R.string.calc_keep_history_info), get = { prefs.keepHistory }, set = { prefs.keepHistory = it }),
                    SettingsRow.Action(s(R.string.calc_clear_history), danger = true, value = { CalcHistory.all(this).size.toString() }) { a ->
                        PlentyDialogs.show(a, s(R.string.calc_clear_history), s(R.string.calc_clear_history_sure), s(R.string.calc_clear), {
                            CalcHistory.clear(a)
                            toast(R.string.calc_history_cleared)
                            screen.draw()
                        }, s(android.R.string.cancel))
                    },
                )
            ),
        )
    )

    private fun about() = SettingsPage(
        ABOUT, s(R.string.calc_about), org.fossify.commons.R.drawable.plenty_ic_about, s(R.string.calc_about_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.calc_version), value = { BuildConfig.VERSION_NAME }) {},
                    SettingsRow.Action(s(R.string.calc_licence), value = { "GPL-3.0" }) { open(it, "$REPO/blob/main/LICENSE") },
                    SettingsRow.Action(s(R.string.calc_source), value = { REPO.removePrefix("https://") }) { open(it, REPO) },
                )
            ),
            SettingsSection(null, listOf(SettingsRow.Note(s(R.string.calc_privacy)))),
        )
    )

    private fun open(activity: Activity, url: String) {
        try {
            activity.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
        } catch (_: Exception) {
        }
    }

    companion object {
        const val CALCULATOR = "calculator"
        const val ABOUT = "about"
        private const val REPO = "https://github.com/plentysoftware/plenty-weather"
    }
}
