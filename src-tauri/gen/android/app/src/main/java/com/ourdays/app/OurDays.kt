package com.ourdays.app

import android.app.Application

class OurDays : Application() {
    override fun onCreate() { super.onCreate(); Notify.channels(this); runCatching { Update.schedule(this) }; if (prefs(this).getBoolean("enabled", false)) runCatching { Jobs.periodic(this) } }
}
