package org.plentysoftware.weather

/** Plenty Weather's application (Fossify's, which sets up the shared code). No server: everything stays here. */
class CalcApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        org.plentysoftware.share.PlentyData.app = CalcData
        org.plentysoftware.welcome.PlentyWelcome.offerJoin = false
        org.plentysoftware.welcome.PlentyWelcome.privacyNote = getString(R.string.calc_privacy_title) to getString(R.string.calc_privacy)
    }
}
