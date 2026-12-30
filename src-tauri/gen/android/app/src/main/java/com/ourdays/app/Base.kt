package com.ourdays.app

import android.Manifest
import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.Context
import android.content.Intent
import android.content.SharedPreferences
import android.content.pm.PackageManager
import android.location.Location
import android.location.LocationManager
import android.os.BatteryManager
import android.os.PowerManager
import android.os.SystemClock
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.security.KeyStore
import java.time.LocalDate
import java.time.ZoneOffset
import java.util.TimeZone
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

const val CH_TRIP = "trip"
const val CH_ASK = "ask"

fun prefs(c: Context): SharedPreferences = c.getSharedPreferences("recorder", Context.MODE_PRIVATE)
fun tzMinutes(t: Long = System.currentTimeMillis()) = TimeZone.getDefault().getOffset(t) / 60000
fun has(c: Context, p: String) = c.checkSelfPermission(p) == PackageManager.PERMISSION_GRANTED
fun canLocate(c: Context) = has(c, Manifest.permission.ACCESS_FINE_LOCATION)
fun canLocateAlways(c: Context) = canLocate(c) && has(c, Manifest.permission.ACCESS_BACKGROUND_LOCATION)
fun locationOn(c: Context) = (c.getSystemService(Context.LOCATION_SERVICE) as LocationManager).isLocationEnabled
fun batteryPct(c: Context) = (c.getSystemService(Context.BATTERY_SERVICE) as BatteryManager).getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY)
fun charging(c: Context) = (c.getSystemService(Context.BATTERY_SERVICE) as BatteryManager).isCharging
fun unrestricted(c: Context) = (c.getSystemService(Context.POWER_SERVICE) as PowerManager).isIgnoringBatteryOptimizations(c.packageName)
fun themeColor(c: Context) = if (prefs(c).getString("theme", "red") == "pink") 0xFFFF7AB8.toInt() else 0xFFD3122F.toInt()

/** Same line format as the Rust and web logs, in the same daily file. Appending one line is safe if the app dies. */
object Log {
    fun d(c: Context, event: String, vararg data: Pair<String, Any?>) = write(c, "info", event, data)
    fun w(c: Context, event: String, vararg data: Pair<String, Any?>) = write(c, "warn", event, data)
    private fun write(c: Context, level: String, event: String, data: Array<out Pair<String, Any?>>) = runCatching {
        val o = JSONObject()
        data.forEach { (k, v) -> o.put(k, v ?: JSONObject.NULL) }
        val line = JSONObject().put("time", System.currentTimeMillis()).put("uptime", SystemClock.elapsedRealtime()).put("source", "kotlin")
            .put("level", level).put("event", event).put("trip_or_day_id", prefs(c).getString("trip", null) ?: JSONObject.NULL).put("data", o)
        val dir = File(c.dataDir, "logs").apply { mkdirs() }
        FileOutputStream(File(dir, "${LocalDate.now(ZoneOffset.UTC)}.jsonl"), true).use { it.write((line.toString() + "\n").toByteArray()) }
    }
}

/** Raw points wait here until the Rust core takes them. Works with no screen and no Rust. */
/**
 * New points wait here as plain lines until the Rust side takes them (import_recorder in db.rs).
 * Not a database on purpose: Android's SQLite and Rust's are two copies in one process, and when one closes a shared file it breaks the other.
 * A file is only ever added to, one whole line per write. A new file starts every ten minutes.
 */
class Points private constructor(c: Context) {
    private val dir = File(c.dataDir, "rec").apply { mkdirs() }
    @Synchronized private fun line(s: String) {
        java.io.FileOutputStream(File(dir, "${System.currentTimeMillis() / 600_000}.csv"), true).use { it.write((s + "\n").toByteArray()); it.fd.sync() }
    }
    fun add(l: Location, src: String, t: Long = l.time) {
        val acc = if (l.hasAccuracy()) l.accuracy.toDouble() else 50.0; val spd = if (l.hasSpeed()) l.speed.toDouble() else 0.0
        line("p,${t / 1000},${l.latitude},${l.longitude},$acc,$spd,$src,${tzMinutes(t)}")
    }
    fun event(kind: String) = line("e,${System.currentTimeMillis() / 1000},$kind")
    fun waiting(): Int = dir.list()?.size ?: 0
    companion object {
        @Volatile private var one: Points? = null
        fun of(c: Context) = one ?: synchronized(this) { one ?: Points(c.applicationContext).also { one = it } }
    }
}

/** The AI key and the pairing key, locked with a key that never leaves Android's Keystore. */
object Secrets {
    private const val ALIAS = "ourdays"
    private fun key(): SecretKey {
        val ks = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (ks.getEntry(ALIAS, null) as? KeyStore.SecretKeyEntry)?.let { return it.secretKey }
        return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore").apply {
            init(KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT).setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).build())
        }.generateKey()
    }
    @Synchronized fun get(c: Context): String {
        val s = c.getSharedPreferences("secrets", Context.MODE_PRIVATE).getString("v", null) ?: return "{}"
        return runCatching {
            val b = Base64.decode(s, Base64.NO_WRAP)
            val x = Cipher.getInstance("AES/GCM/NoPadding").apply { init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(128, b, 0, 12)) }
            String(x.doFinal(b, 12, b.size - 12))
        }.getOrElse { Log.w(c, "secrets_unreadable", "why" to it.javaClass.simpleName); "{}" }
    }
    @Synchronized fun set(c: Context, json: String) {
        val x = Cipher.getInstance("AES/GCM/NoPadding").apply { init(Cipher.ENCRYPT_MODE, key()) }
        val b = x.iv + x.doFinal(json.toByteArray())
        c.getSharedPreferences("secrets", Context.MODE_PRIVATE).edit().putString("v", Base64.encodeToString(b, Base64.NO_WRAP)).commit()
    }
}

/** The Rust core, called without a screen. */
object Native {
    init { System.loadLibrary("ourdays_lib") }
    external fun api(dir: String, secrets: String, cmd: String, args: String): String?
    fun call(c: Context, cmd: String, args: JSONObject = JSONObject()): JSONObject {
        val r = JSONObject(api(c.dataDir.path, Secrets.get(c), cmd, args.toString()) ?: "{\"error\":\"no reply\"}")
        if (r.has("error")) Log.w(c, "native_error", "command" to cmd)
        return r
    }
}

object Notify {
    fun channels(c: Context) {
        val m = c.getSystemService(NotificationManager::class.java)
        m.createNotificationChannel(NotificationChannel(CH_TRIP, "Recording a trip", NotificationManager.IMPORTANCE_LOW))
        m.createNotificationChannel(NotificationChannel(CH_ASK, "Questions and problems", NotificationManager.IMPORTANCE_DEFAULT))
    }
    fun open(c: Context): Intent = Intent(c, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
}
