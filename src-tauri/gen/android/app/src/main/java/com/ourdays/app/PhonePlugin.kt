package com.ourdays.app

import android.Manifest
import android.app.Activity
import android.content.ComponentName
import android.content.Intent
import android.content.pm.PackageManager
import android.content.res.Resources
import android.net.ConnectivityManager
import android.net.Uri
import android.os.Build
import android.provider.MediaStore
import android.provider.Settings
import android.webkit.MimeTypeMap
import android.webkit.WebView
import androidx.activity.result.ActivityResult
import androidx.core.content.FileProvider
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import com.google.mlkit.vision.barcode.common.Barcode
import com.google.mlkit.vision.codescanner.GmsBarcodeScannerOptions
import com.google.mlkit.vision.codescanner.GmsBarcodeScanning
import org.json.JSONObject
import java.io.File
import java.util.Currency
import java.util.Locale
import kotlin.concurrent.thread

@InvokeArg class Args { var kind: String = ""; var json: String = ""; var file: String = ""; var on: Boolean = false; var name: String = ""; var lat: Double = 0.0; var lng: Double = 0.0 }

/** Swapping the launcher icon closes the app on older Android, so it waits until setup is done and the app is out of view. */
object Icon {
    fun apply(c: android.content.Context) {
        if (!prefs(c).getBoolean("enabled", false)) return
        val pink = prefs(c).getString("theme", "red") == "pink"; val pm = c.packageManager
        for ((n, on) in listOf("Pink" to pink, "Red" to !pink).sortedByDescending { it.second }) {
            val s = if (on) PackageManager.COMPONENT_ENABLED_STATE_ENABLED else PackageManager.COMPONENT_ENABLED_STATE_DISABLED; val cn = ComponentName(c, "com.ourdays.app.$n"); val now = pm.getComponentEnabledSetting(cn)
            if (now != s && !(now == PackageManager.COMPONENT_ENABLED_STATE_DEFAULT && on == (n == "Red"))) pm.setComponentEnabledSetting(cn, s, PackageManager.DONT_KILL_APP)
        }
    }
}

@TauriPlugin
class PhonePlugin(private val a: Activity) : Plugin(a) {
    private fun a(i: Invoke) = i.parseArgs(Args::class.java)
    override fun load(webView: WebView) {
        val old = Thread.getDefaultUncaughtExceptionHandler()
        Thread.setDefaultUncaughtExceptionHandler { t, e -> Log.w(a, "crash", "type" to e.javaClass.name, "at" to e.stackTrace.take(6).joinToString(" < ") { "${it.className.substringAfterLast('.')}.${it.methodName}:${it.lineNumber}" }); old?.uncaughtException(t, e) }
        Notify.channels(a); Health.exits(a); look() // a cold start loads this after the first onResume
    }
    private fun look() { if (prefs(a).getBoolean("enabled", false) && !RecorderService.live) Wake.arm(a.applicationContext, "opened") }
    override fun onResume() = look()

    @Command fun secretsGet(i: Invoke) = i.resolve(JSObject().put("json", Secrets.get(a)))
    @Command fun secretsSet(i: Invoke) { Secrets.set(a, a(i).json); i.resolve() }

    @Command fun status(i: Invoke) {
        val bg = Build.VERSION.SDK_INT
        i.resolve(JSObject().apply {
            put("notifications", bg < 33 || has(a, "android.permission.POST_NOTIFICATIONS")); put("activity", has(a, Manifest.permission.ACTIVITY_RECOGNITION)); put("location", canLocate(a)); put("always", canLocateAlways(a))
            put("photos", Photos.allowed(a)); put("battery", unrestricted(a)); put("location_on", locationOn(a)); put("play", hasPlay(a))
            put("paused", Wake.paused(a)); put("recording", RecorderService.live); put("enabled", prefs(a).getBoolean("enabled", false)); put("mode", Wake.mode(a))
            put("wifi", !a.getSystemService(ConnectivityManager::class.java).isActiveNetworkMetered)
            put("top", MainActivity.top); put("bottom", MainActivity.bottom); put("model", Build.MODEL); put("maker", Build.MANUFACTURER); put("android", Build.VERSION.RELEASE); put("sdk", bg)
            put("updates", Update.allowed(a)); put("transparency", !reduceBlur()); put("currency", runCatching { Currency.getInstance(Locale.getDefault()).currencyCode }.getOrDefault("USD"))
        })
    }
    /** Phones that can't blur windows, or have it switched off, get solid panels. */
    private fun reduceBlur() = Build.VERSION.SDK_INT >= 31 && Settings.Global.getInt(a.contentResolver, "disable_window_blurs", 0) == 1

    /** Asks for one permission. If Android won't show the question any more, opens the app's settings page. */
    @Command fun ask(i: Invoke) {
        val k = a(i).kind
        val p: Array<String> = when (k) {
            "notifications" -> if (Build.VERSION.SDK_INT >= 33) arrayOf("android.permission.POST_NOTIFICATIONS") else emptyArray()
            "activity" -> arrayOf(Manifest.permission.ACTIVITY_RECOGNITION)
            "location" -> arrayOf(Manifest.permission.ACCESS_FINE_LOCATION, Manifest.permission.ACCESS_COARSE_LOCATION)
            "always" -> arrayOf(Manifest.permission.ACCESS_BACKGROUND_LOCATION)
            "photos" -> Photos.permissions()
            "battery" -> { runCatching { a.startActivity(Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, Uri.parse("package:${a.packageName}"))) }.onFailure { settings() }; i.resolve(); return }
            "location_on" -> { a.startActivity(Intent(Settings.ACTION_LOCATION_SOURCE_SETTINGS)); i.resolve(); return }
            "updates" -> { updates(); i.resolve(); return }
            else -> { settings(); i.resolve(); return }
        }
        Log.d(a, "permission_asked", "kind" to k)
        if (p.isEmpty() || p.all { has(a, it) }) { i.resolve(); return }
        val asked = "asked_$k"
        if (prefs(a).getInt(asked, 0) >= 1 && !a.shouldShowRequestPermissionRationale(p[0])) settings() else a.requestPermissions(p, 77)
        prefs(a).edit().putInt(asked, prefs(a).getInt(asked, 0) + 1).apply(); i.resolve()
    }
    private fun settings() = a.startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:${a.packageName}")))
    private fun updates() = runCatching { a.startActivity(Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:${a.packageName}"))) }.onFailure { settings() }

    /** "" says how things stand, "look" checks for a new version, "get" downloads and installs it, "auto" turns updating by itself on or off. */
    @Command fun update(i: Invoke) {
        val x = a(i); val c = a.applicationContext
        thread {
            try {
                when (x.kind) {
                    "look" -> Update.look(c, x.on)
                    "auto" -> prefs(c).edit().putBoolean("upd_auto", x.on).commit()
                    "get" -> { if (RecorderService.live) throw Update.Say("A trip is being saved. Update when it ends."); Update.fetch(c); if (Update.allowed(c)) Update.install(c, "by_hand") else a.runOnUiThread { updates() } }
                }
                i.resolve(JSObject(Update.state(c).toString()))
            } catch (e: Throwable) { if (e !is Update.Say) Log.w(c, "update_failed", "why" to (e.message ?: e.javaClass.simpleName).take(80)); i.reject(if (e is Update.Say) e.message else if (x.kind == "look") "Could not look for a new version. Check your internet." else "The update could not be downloaded. Try again.") }
        }
    }
    @Command fun appSettings(i: Invoke) { settings(); i.resolve() }

    /** Turns the recorder on after setup, or changes how it starts. */
    @Command fun recorder(i: Invoke) {
        val x = a(i); val e = prefs(a).edit(); if (x.kind.isNotEmpty()) e.putString("mode", x.kind)
        if (!prefs(a).contains("photos_from")) e.putLong("photos_from", System.currentTimeMillis() - 24 * 3600_000L)
        e.putBoolean("enabled", x.on).commit(); Log.d(a, "recorder_set", "on" to x.on, "mode" to Wake.mode(a), "always" to canLocateAlways(a), "activity" to has(a, Manifest.permission.ACTIVITY_RECOGNITION), "battery_free" to unrestricted(a))
        if (x.on) { Jobs.periodic(a); Wake.arm(a.applicationContext, "setup") } else a.stopService(Intent(a, RecorderService::class.java)); i.resolve()
    }
    @Command fun pause(i: Invoke) { Wake.pause(a.applicationContext, a(i).on); i.resolve() }
    @Command fun record(i: Invoke) { i.resolve(JSObject().put("ok", RecorderService.start(a.applicationContext, "by_hand"))) }

    /** Remembers the colour. The launcher icon follows once the app is out of view (Icon.apply). */
    @Command fun theme(i: Invoke) { prefs(a).edit().putString("theme", if (a(i).kind == "pink") "pink" else "red").apply(); i.resolve() }
    @Command fun photos(i: Invoke) { thread { val n = runCatching { PrepareWorker.photos(a) }.getOrDefault(0); i.resolve(JSObject().put("added", n)) } }
    @Command fun pick(i: Invoke) {
        val x = if (Build.VERSION.SDK_INT >= 33) Intent(MediaStore.ACTION_PICK_IMAGES).setType("image/*").putExtra(MediaStore.EXTRA_PICK_IMAGES_MAX, 50) else Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("image/*").putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true)
        startActivityForResult(i, x, "picked")
    }
    @ActivityCallback fun picked(i: Invoke, r: ActivityResult) {
        val d = r.data; val u = d?.clipData?.let { c -> (0 until c.itemCount).map { c.getItemAt(it).uri } } ?: listOfNotNull(d?.data)
        thread { val l = Photos.picked(a, u); val n = if (l.length() > 0) Native.call(a, "photos_add", JSONObject().put("photos", l)).optJSONObject("ok")?.optInt("added") ?: 0 else 0; i.resolve(JSObject().put("chosen", u.size).put("added", n).put("without_time", u.size - l.length())) }
    }
    private fun type(f: File) = MimeTypeMap.getSingleton().getMimeTypeFromExtension(f.extension) ?: "application/octet-stream"
    @Command fun share(i: Invoke) {
        val x = a(i)
        if (x.file.isEmpty()) { a.startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, x.name), null)); i.resolve(); return }
        val src = File(x.file); val f = File(File(a.cacheDir, "share").apply { mkdirs(); listFiles()?.forEach { it.delete() } }, src.name); src.copyTo(f, true); src.delete()
        val u = FileProvider.getUriForFile(a, "${a.packageName}.fileprovider", f)
        a.startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).setType(type(f)).putExtra(Intent.EXTRA_STREAM, u).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION).apply { clipData = android.content.ClipData.newRawUri("", u) }, null)); i.resolve()
    }
    private var saving: File? = null
    @Command fun save(i: Invoke) { val f = File(a(i).file); saving = f; startActivityForResult(i, Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType(type(f)).putExtra(Intent.EXTRA_TITLE, f.name), "saved") }
    @ActivityCallback fun saved(i: Invoke, r: ActivityResult) {
        val u = r.data?.data; val f = saving
        thread { val ok = u != null && f != null && runCatching { a.contentResolver.openOutputStream(u)!!.use { o -> f.inputStream().use { it.copyTo(o) } } }.isSuccess; f?.delete(); i.resolve(JSObject().put("saved", ok).put("cancelled", u == null)) }
    }
    @Command fun open(i: Invoke) = startActivityForResult(i, Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*"), "opened")
    @ActivityCallback fun opened(i: Invoke, r: ActivityResult) {
        val u = r.data?.data ?: return i.resolve(JSObject().put("file", ""))
        thread { val f = File(a.cacheDir, "restore.odb"); val ok = runCatching { a.contentResolver.openInputStream(u)!!.use { s -> f.outputStream().use { s.copyTo(it) } } }.isSuccess; i.resolve(JSObject().put("file", if (ok) f.path else "")) }
    }
    @Command fun scan(i: Invoke) {
        if (!hasPlay(a)) { i.reject("This phone has no code scanner. Paste the code instead."); return }
        GmsBarcodeScanning.getClient(a, GmsBarcodeScannerOptions.Builder().setBarcodeFormats(Barcode.FORMAT_QR_CODE).build()).startScan().addOnSuccessListener { i.resolve(JSObject().put("code", it.rawValue ?: "")) }.addOnCanceledListener { i.resolve(JSObject().put("code", "")) }.addOnFailureListener { i.reject("The scanner is not ready yet. Paste the code instead.") }
    }
    @Command fun maps(i: Invoke) {
        val x = a(i); val u = Uri.parse("https://www.google.com/maps/dir/?api=1&destination=${x.lat},${x.lng}")
        runCatching { a.startActivity(Intent(Intent.ACTION_VIEW, u)) }.onSuccess { i.resolve() }.onFailure { i.reject("No app can open a map link.") }
    }
}
