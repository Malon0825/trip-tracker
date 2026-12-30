package com.ourdays.app

import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.net.ConnectivityManager
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.work.Constraints
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.NetworkType
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.Worker
import androidx.work.WorkerParameters
import org.json.JSONObject
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Keeps the app up to date from its published releases on GitHub.
 * Android only accepts an update signed with the same key as the app on the phone, so nobody else's file can get in.
 */
object Update {
    private const val FROM = "https://github.com/Malon0825/trip-tracker/releases/download/"
    private const val LOOK_EVERY = 6 * 3600_000L
    private val busy = AtomicBoolean()
    @Volatile var percent = -1; private set

    private fun parts(v: String) = Regex("^v?(\\d+)\\.(\\d+)\\.(\\d+)$").find(v)?.groupValues?.drop(1)?.map { it.toInt() }
    fun newer(a: String, b: String): Boolean { val x = parts(a) ?: return false; val y = parts(b) ?: return false; for (i in 0..2) if (x[i] != y[i]) return x[i] > y[i]; return false }
    private fun latest(c: Context) = prefs(c).getString("upd_version", null)?.takeIf { newer(it, BuildConfig.VERSION_NAME) }
    private fun dir(c: Context) = File(c.cacheDir, "update")
    private fun file(c: Context) = latest(c)?.let { File(dir(c), "$it.apk") }?.takeIf { it.exists() }
    fun allowed(c: Context) = c.packageManager.canRequestPackageInstalls()
    private fun automatic(c: Context) = prefs(c).getBoolean("upd_auto", true)
    /** Android 12 and newer let an app update itself without a question. */
    private fun silent(c: Context) = Build.VERSION.SDK_INT >= 31 && allowed(c)

    fun state(c: Context): JSONObject = JSONObject().put("current", BuildConfig.VERSION_NAME).put("latest", latest(c) ?: "").put("ready", file(c) != null).put("allowed", allowed(c)).put("auto", automatic(c))
        .put("silent", silent(c)).put("mb", Math.round(prefs(c).getLong("upd_size", 0) / 1e6)).put("percent", percent).put("busy", busy.get()).put("looked", prefs(c).getLong("upd_at", 0))

    fun schedule(c: Context) = WorkManager.getInstance(c).enqueueUniquePeriodicWork("update", ExistingPeriodicWorkPolicy.KEEP,
        PeriodicWorkRequestBuilder<UpdateWorker>(6, TimeUnit.HOURS).setConstraints(Constraints.Builder().setRequiredNetworkType(NetworkType.UNMETERED).setRequiresBatteryNotLow(true).build()).build())

    private fun open(u: String) = (URL(u).openConnection() as HttpURLConnection).apply { connectTimeout = 15_000; readTimeout = 30_000; setRequestProperty("User-Agent", "OurDays") }

    /** Asks GitHub for the newest release. A few KB. */
    @Synchronized fun look(c: Context, now: Boolean) {
        val p = prefs(c); if (!now && System.currentTimeMillis() - p.getLong("upd_at", 0) < LOOK_EVERY) return
        val h = open(BuildConfig.FEED)
        try {
            h.setRequestProperty("Accept", "application/vnd.github+json")
            if (h.responseCode != 200) throw java.io.IOException("status ${h.responseCode}")
            val r = JSONObject(h.inputStream.use { it.readBytes().decodeToString() }); val v = r.getString("tag_name").removePrefix("v"); val l = r.getJSONArray("assets")
            val a = (0 until l.length()).map { l.getJSONObject(it) }.firstOrNull { it.getString("name").endsWith(".apk") && it.getString("browser_download_url").startsWith(FROM) && it.optString("digest").startsWith("sha256:") }
            val e = p.edit().putLong("upd_at", System.currentTimeMillis())
            if (a != null && parts(v) != null) e.putString("upd_version", v).putString("upd_url", a.getString("browser_download_url")).putString("upd_sha", a.getString("digest").removePrefix("sha256:")).putLong("upd_size", a.getLong("size"))
            e.commit()
        } finally { h.disconnect() }
        dir(c).listFiles()?.filter { it.name != "${latest(c)}.apk" && !busy.get() }?.forEach { it.delete() } // files of older versions
        latest(c)?.let { Log.d(c, "update_found", "version" to it) }
    }

    /** Downloads the newest version and checks it is whole, ours and newer. Only one download runs at a time. */
    fun fetch(c: Context) {
        val v = latest(c) ?: return; if (file(c) != null) return
        if (!busy.compareAndSet(false, true)) throw Say("The update is already downloading.")
        val part = File(dir(c).apply { mkdirs() }, "$v.part"); val p = prefs(c); val size = p.getLong("upd_size", 0); val h = open(p.getString("upd_url", "")!!)
        try {
            if (h.responseCode != 200) throw java.io.IOException("status ${h.responseCode}")
            val md = MessageDigest.getInstance("SHA-256"); var n = 0L; percent = 0
            h.inputStream.use { i -> part.outputStream().use { o -> val b = ByteArray(65536); while (true) { val r = i.read(b); if (r < 0) break; n += r; if (n > size) throw java.io.IOException("too long"); md.update(b, 0, r); o.write(b, 0, r); percent = if (size > 0) (n * 100 / size).toInt() else 0 } } }
            if (md.digest().joinToString("") { "%02x".format(it) } != p.getString("upd_sha", "")) throw java.io.IOException("the file is damaged")
            val i = c.packageManager.getPackageArchiveInfo(part.path, 0); val mine = c.packageManager.getPackageInfo(c.packageName, 0).longVersionCode
            if (i == null || i.packageName != c.packageName || i.longVersionCode <= mine) throw java.io.IOException("not a newer version of this app")
            if (!part.renameTo(File(dir(c), "$v.apk"))) throw java.io.IOException("could not be saved")
            Log.d(c, "update_downloaded", "version" to v, "bytes" to n)
        } finally { h.disconnect(); part.delete(); percent = -1; busy.set(false) }
    }

    /** Hands the file to Android. When it works, Android closes the app and puts the new one in its place. */
    fun install(c: Context, why: String) {
        val f = file(c) ?: return; val pi = c.packageManager.packageInstaller
        pi.mySessions.forEach { runCatching { pi.abandonSession(it.sessionId) } }
        val s = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL).apply { setAppPackageName(c.packageName); setSize(f.length()); if (Build.VERSION.SDK_INT >= 31) setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED) }
        Log.d(c, "update_install", "version" to latest(c), "why" to why, "silent" to silent(c))
        pi.openSession(pi.createSession(s)).use { x ->
            x.openWrite("app", 0, f.length()).use { o -> f.inputStream().use { it.copyTo(o) }; x.fsync(o) }
            x.commit(PendingIntent.getBroadcast(c, 20, Intent(c, UpdateReceiver::class.java).setAction("com.ourdays.app.UPDATED"), PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_MUTABLE).intentSender)
        }
    }

    /**
     * Runs in the background. It never interrupts a trip, and waits until nobody is using the phone.
     * Google Play Protect can still ask to scan a version it hasn't seen before. So it tries once a day at most, and a "no" is final for that version.
     */
    fun auto(c: Context) {
        val v = latest(c) ?: return; val p = prefs(c)
        if (!automatic(c) || file(c) == null || RecorderService.live || p.getBoolean("recording", false) || MainActivity.shown) return
        if (c.getSystemService(android.os.PowerManager::class.java).isInteractive) return
        val tries = if (p.getString("upd_tried", "") == v) p.getInt("upd_tries", 0) else 0
        val now = System.currentTimeMillis()
        if (!silent(c) || tries >= 3) tell(c, v, null)
        else if (tries == 0 || now - p.getLong("upd_tried_at", 0) > 24 * 3600_000L) { p.edit().putString("upd_tried", v).putInt("upd_tries", tries + 1).putLong("upd_tried_at", now).commit(); install(c, "auto") }
    }
    /** Says once for each version that it is ready. */
    fun tell(c: Context, v: String, ask: Intent?) {
        if (prefs(c).getString("upd_told", "") == v) return
        Notify.channels(c); prefs(c).edit().putString("upd_told", v).apply()
        val go = PendingIntent.getActivity(c, 21, ask ?: Notify.open(c), PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
        runCatching { c.getSystemService(NotificationManager::class.java).notify(5, NotificationCompat.Builder(c, CH_ASK).setSmallIcon(R.drawable.ic_heart).setColor(themeColor(c)).setContentTitle("A new version is ready").setContentText("Tap to update Our Days to $v.").setContentIntent(go).setAutoCancel(true).build()) }
    }
    class Say(m: String) : Exception(m)
}

/** Looks for a new version a few times a day on Wi-Fi, and gets it. */
class UpdateWorker(c: Context, p: WorkerParameters) : Worker(c, p) {
    override fun doWork(): Result {
        val c = applicationContext; if (!prefs(c).getBoolean("upd_auto", true)) return Result.success()
        try { Update.look(c, true); Update.fetch(c); Update.auto(c) } catch (e: Throwable) { Log.w(c, "update_failed", "why" to (e.message ?: e.javaClass.simpleName).take(80)) }
        return Result.success()
    }
}

/** Android's answer to an update. */
class UpdateReceiver : BroadcastReceiver() {
    override fun onReceive(c: Context, i: Intent) {
        val s = i.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)
        if (s == PackageInstaller.STATUS_PENDING_USER_ACTION) {
            @Suppress("DEPRECATION") val ask = i.getParcelableExtra<Intent>(Intent.EXTRA_INTENT)?.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK) ?: return
            Log.d(c, "update_asks", "shown" to MainActivity.shown)
            if (MainActivity.shown) c.startActivity(ask) else prefs(c).getString("upd_version", null)?.let { Update.tell(c, it, ask) }
        } else {
            Log.d(c, "update_result", "status" to s, "why" to i.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE)?.take(100))
            if (s == PackageInstaller.STATUS_FAILURE_ABORTED || s == PackageInstaller.STATUS_FAILURE_BLOCKED) prefs(c).edit().putString("upd_tried", prefs(c).getString("upd_version", "")).putInt("upd_tries", 9).commit()
        }
    }
}
