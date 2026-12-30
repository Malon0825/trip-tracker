package com.ourdays.app

import android.os.SystemClock
import android.app.AlarmManager
import android.annotation.SuppressLint
import android.app.ActivityManager
import android.app.Notification
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ServiceInfo
import android.location.Location
import android.location.LocationListener
import android.location.LocationManager
import android.net.ConnectivityManager
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.provider.Settings
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat
import androidx.work.*
import com.google.android.gms.common.ConnectionResult
import com.google.android.gms.common.GoogleApiAvailability
import com.google.android.gms.location.*
import com.google.android.gms.tasks.CancellationTokenSource
import org.json.JSONArray
import org.json.JSONObject
import java.time.LocalDate
import java.util.concurrent.TimeUnit

const val STILL_MS = 10 * 60_000L
const val STILL_M = 100f
const val FENCE_M = 150f
private const val EVERY_MS = 10_000L
/** After a stop: a light watch without GPS, because Android is slow to notice leaving a place it has only just learned. */
private const val WATCH_MS = 8 * 60_000L

fun hasPlay(c: Context) = GoogleApiAvailability.getInstance().isGooglePlayServicesAvailable(c) == ConnectionResult.SUCCESS

/** Records while travelling, and turns itself off after ten still minutes. */
class RecorderService : Service() {
    private val main = Handler(Looper.getMainLooper())
    private val recent = ArrayDeque<Location>()
    private var lastGood: Location? = null
    private var lastFixAt = 0L
    private var startedAt = 0L
    private var first = true
    private var running = false
    private var minuteN = 0; private var minuteBad = 0; private var minuteAcc = 0f; private var total = 0
    private var gapLogged = false
    private var watchUntil = 0L
    private val fused by lazy { LocationServices.getFusedLocationProviderClient(this) }
    private val callback = object : LocationCallback() { override fun onLocationResult(r: LocationResult) { r.locations.forEach(::onFix) } }
    private val plain = LocationListener { onFix(it) }
    private val providers = object : BroadcastReceiver() {
        override fun onReceive(c: Context, i: Intent) { val on = locationOn(c); Log.d(c, "phone_location", "on" to on); if (!on) Wake.askLocationOn(c) }
    }
    override fun onBind(i: Intent?): IBinder? = null

    override fun onStartCommand(i: Intent?, flags: Int, id: Int): Int {
        val why = i?.getStringExtra("why") ?: "system_restart"
        Notify.channels(this)
        try {
            ServiceCompat.startForeground(this, 1, note(), ServiceInfo.FOREGROUND_SERVICE_TYPE_LOCATION)
        } catch (e: Exception) {
            Log.w(this, "start_refused", "why" to e.javaClass.simpleName, "wake" to why); stopSelf(); return START_NOT_STICKY
        }
        when {
            i?.action == PAUSE -> { Wake.pause(this, true); return START_NOT_STICKY }
            Wake.paused(this) || !canLocate(this) -> { Log.d(this, "start_skipped", "paused" to Wake.paused(this), "allowed" to canLocate(this)); leave(); return START_NOT_STICKY }
            running -> { if (watchUntil > 0 && why != "after_swipe") resume(why); return START_STICKY }
        }
        running = true; live = true; self = this; startedAt = System.currentTimeMillis(); lastFixAt = startedAt; total = 0; first = true
        prefs(this).edit().putBoolean("recording", true).putString("trip", "r${startedAt / 1000}").apply()
        Log.d(this, "service_start", "wake" to why, "battery" to batteryPct(this), "charging" to charging(this)); Health.mark(this, "recording")
        getSystemService(NotificationManager::class.java).cancel(2)
        registerReceiver(providers, IntentFilter(LocationManager.PROVIDERS_CHANGED_ACTION))
        if (!locationOn(this)) Wake.askLocationOn(this)
        listen(); main.postDelayed(tick, 60_000)
        return START_STICKY
    }
    @SuppressLint("MissingPermission")
    private fun listen() {
        val play = hasPlay(this)
        if (play) fused.requestLocationUpdates(LocationRequest.Builder(Priority.PRIORITY_HIGH_ACCURACY, EVERY_MS).setMinUpdateIntervalMillis(5_000).setWaitForAccurateLocation(false).build(), callback, Looper.getMainLooper())
        else (getSystemService(LOCATION_SERVICE) as LocationManager).let { m -> listOf(LocationManager.GPS_PROVIDER, LocationManager.NETWORK_PROVIDER).filter { it in m.allProviders }.forEach { m.requestLocationUpdates(it, EVERY_MS, 0f, plain, Looper.getMainLooper()) } }
        Log.d(this, "gps_on", "play_services" to play)
    }
    private fun unlisten() { runCatching { fused.removeLocationUpdates(callback) }; runCatching { (getSystemService(LOCATION_SERVICE) as LocationManager).removeUpdates(plain) } }
    @SuppressLint("MissingPermission")
    private fun watch(l: Location) {
        watchUntil = System.currentTimeMillis() + WATCH_MS; unlisten(); recent.clear(); lastGood = l
        prefs(this).edit().putBoolean("recording", false).apply(); getSystemService(NotificationManager::class.java).notify(1, note()); Log.d(this, "watch_start")
        if (hasPlay(this)) fused.requestLocationUpdates(LocationRequest.Builder(Priority.PRIORITY_BALANCED_POWER_ACCURACY, 20_000).setMinUpdateIntervalMillis(10_000).build(), callback, Looper.getMainLooper())
        else (getSystemService(LOCATION_SERVICE) as LocationManager).let { m -> listOf(LocationManager.NETWORK_PROVIDER, LocationManager.GPS_PROVIDER).firstOrNull { it in m.allProviders }?.let { m.requestLocationUpdates(it, 20_000, 0f, plain, Looper.getMainLooper()) } }
        main.removeCallbacks(tick); main.postDelayed(tick, 60_000)
    }
    private fun resume(why: String) {
        if (!running || watchUntil == 0L) return
        watchUntil = 0; unlisten(); startedAt = System.currentTimeMillis(); lastFixAt = startedAt; lastGood = null; recent.clear(); first = true; total = 0; gapLogged = false
        prefs(this).edit().putBoolean("recording", true).putString("trip", "r${startedAt / 1000}").apply()
        Log.d(this, "watch_moved", "why" to why); getSystemService(NotificationManager::class.java).notify(1, note()); listen(); main.removeCallbacks(tick); main.postDelayed(tick, 60_000)
    }
    private fun onFix(l: Location) {
        if (!running) return
        if (watchUntil > 0) {
            val from = lastGood ?: return
            if (l.hasAccuracy() && l.accuracy <= 150f && l.distanceTo(from) > FENCE_M + l.accuracy) resume("position") else return
        }
        val bad = !l.hasAccuracy() || l.accuracy > 100f
        minuteN++; if (bad) minuteBad++; minuteAcc += if (l.hasAccuracy()) l.accuracy else 200f
        val now = System.currentTimeMillis()
        if (gapLogged) { Log.d(this, "gap_end", "seconds" to (now - lastFixAt) / 1000); gapLogged = false }
        lastFixAt = now; total++
        // the moment is the phone's clock, so a replayed or drifting GPS clock can't reorder points
        runCatching { Points.of(this).add(l, if (first && !bad) "wake" else "gps", now) }.onFailure { Log.w(this, "save_failed", "why" to it.javaClass.simpleName) }
        if (bad) return
        first = false
        l.time = now; lastGood = l; recent.addLast(l)
        while (recent.size > 1 && now - recent[1].time >= STILL_MS) recent.removeFirst()
        if (now - recent.first().time >= STILL_MS && recent.all { it.distanceTo(l) <= STILL_M }) still("still")
    }
    private val tick = object : Runnable {
        override fun run() {
            if (!running) return
            val now = System.currentTimeMillis()
            if (watchUntil > 0) { if (now >= watchUntil) { Log.d(this@RecorderService, "watch_end"); leave() } else main.postDelayed(this, 60_000); return }
            Log.d(this@RecorderService, "minute", "points" to minuteN, "poor" to minuteBad, "accuracy" to if (minuteN > 0) (minuteAcc / minuteN).toInt() else null)
            minuteN = 0; minuteBad = 0; minuteAcc = 0f
            if (now - lastFixAt > 90_000 && !gapLogged) { gapLogged = true; Log.w(this@RecorderService, "gap_start", "location_on" to locationOn(this@RecorderService)) }
            val good = lastGood?.time ?: startedAt
            // indoors there may be no good fix at all: the last good one is the entrance
            if (now - good >= STILL_MS) { still(if (lastGood == null) "no_position" else "no_signal"); return }
            // fixes can stop when the phone does not move
            if (now - lastFixAt >= STILL_MS) { still("no_fixes"); return }
            main.postDelayed(this, 60_000)
        }
    }
    private fun still(why: String) {
        val l = lastGood
        // a second later, so it is not the same moment as the last GPS point
        if (l != null) runCatching { Points.of(this).add(l, "still", System.currentTimeMillis() + 1000) }
        Log.d(this, "still", "why" to why, "points" to total, "minutes" to (System.currentTimeMillis() - startedAt) / 60000)
        if (l != null) { Wake.fence(this, l); watch(l) } else leave()
        Jobs.now(this, "trip_end"); Jobs.soon(this)
    }
    private fun leave() { ServiceCompat.stopForeground(this, ServiceCompat.STOP_FOREGROUND_REMOVE); stopSelf() }
    override fun onTaskRemoved(i: Intent?) { Log.d(this, "removed_from_recents"); if (running) again() else begin("after_swipe"); super.onTaskRemoved(i) }
    /** Android can bring the service back without a normal start (after a swipe it only repeats "task removed"), so it starts itself. */
    private val late = Runnable { begin("late_start") }
    private fun begin(why: String) { if (!running) onStartCommand(Intent().putExtra("why", why), 0, 0) }
    override fun onCreate() { super.onCreate(); main.postDelayed(late, 3_000) }
    /** Swiping the app away ends its process, and Android may take minutes to bring the recorder back. An alarm does it in seconds. */
    @SuppressLint("ScheduleExactAlarm")
    private fun again() {
        val m = getSystemService(AlarmManager::class.java); val t = SystemClock.elapsedRealtime() + 2_000
        val p = PendingIntent.getForegroundService(this, 6, Intent(this, RecorderService::class.java).putExtra("why", "after_swipe"), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        runCatching { if (Build.VERSION.SDK_INT < 31 || m.canScheduleExactAlarms()) m.setExactAndAllowWhileIdle(AlarmManager.ELAPSED_REALTIME_WAKEUP, t, p) else m.setAndAllowWhileIdle(AlarmManager.ELAPSED_REALTIME_WAKEUP, t, p) }.onFailure { Log.w(this, "swipe_alarm_failed", "why" to it.javaClass.simpleName) }
    }
    override fun onDestroy() {
        main.removeCallbacks(late)
        if (running) {
            running = false; live = false; self = null; main.removeCallbacks(tick)
            runCatching { fused.removeLocationUpdates(callback) }; runCatching { (getSystemService(LOCATION_SERVICE) as LocationManager).removeUpdates(plain) }; runCatching { unregisterReceiver(providers) }
            prefs(this).edit().putBoolean("recording", false).remove("trip").apply()
            Log.d(this, "service_stop", "points" to total, "battery" to batteryPct(this)); Health.mark(this, "asleep")
        }
        super.onDestroy()
    }
    private fun note(): Notification {
        val open = PendingIntent.getActivity(this, 1, Notify.open(this), PendingIntent.FLAG_IMMUTABLE)
        val pause = PendingIntent.getBroadcast(this, 2, Intent(this, ActionReceiver::class.java).setAction(PAUSE), PendingIntent.FLAG_IMMUTABLE)
        return NotificationCompat.Builder(this, CH_TRIP).setSmallIcon(R.drawable.ic_heart).setColor(themeColor(this)).setContentTitle(if (watchUntil > 0) "Arrived" else "Recording your trip").setContentText(if (watchUntil > 0) "Checking for a few minutes if you leave again." else "Stops by itself when you do.")
            .setOngoing(true).setSilent(true).setContentIntent(open).addAction(0, "Pause", pause).setForegroundServiceBehavior(NotificationCompat.FOREGROUND_SERVICE_IMMEDIATE).build()
    }
    companion object {
        const val PAUSE = "com.ourdays.app.PAUSE"
        @Volatile var live = false
        @Volatile private var self: RecorderService? = null
        /** A stronger sign of travel while only watching. */
        fun nudge(why: String) { self?.let { s -> s.main.post { s.resume(why) } } }
        fun start(c: Context, why: String): Boolean = try {
            ContextCompat.startForegroundService(c, Intent(c, RecorderService::class.java).putExtra("why", why)); true
        } catch (e: Exception) { Log.w(c, "start_refused", "why" to e.javaClass.simpleName, "wake" to why); false }
    }
}

/** Battery use per hour, while recording and while asleep. */
object Health {
    fun mark(c: Context, next: String) {
        val p = prefs(c); val now = System.currentTimeMillis(); val pct = batteryPct(c)
        val at = p.getLong("health_at", 0); val was = p.getString("health_state", null)
        if (at > 0 && was != null && now - at > 20 * 60_000 && !p.getBoolean("health_charged", false) && !charging(c)) {
            val h = (now - at) / 3_600_000.0
            Log.d(c, "battery_use", "while" to was, "hours" to Math.round(h * 100) / 100.0, "percent_per_hour" to Math.round((p.getInt("health_pct", pct) - pct) / h * 100) / 100.0)
        }
        p.edit().putLong("health_at", now).putInt("health_pct", pct).putString("health_state", next).putBoolean("health_charged", charging(c)).apply()
    }
    fun exits(c: Context) {
        if (Build.VERSION.SDK_INT < 30) return
        val p = prefs(c); val seen = p.getLong("exit_seen", 0)
        val l = (c.getSystemService(Context.ACTIVITY_SERVICE) as ActivityManager).getHistoricalProcessExitReasons(c.packageName, 0, 5).filter { it.timestamp > seen }
        l.forEach { Log.w(c, "last_exit", "reason" to it.reason, "status" to it.status, "about" to it.description?.take(80), "at" to it.timestamp, "importance" to it.importance) }
        l.maxOfOrNull { it.timestamp }?.let { p.edit().putLong("exit_seen", it).apply() }
    }
}

/** Decides when to wake: a vehicle, leaving the place, a restart, or the quarter-hour check. */
object Wake {
    fun paused(c: Context) = prefs(c).getBoolean("paused", false)
    fun mode(c: Context) = prefs(c).getString("mode", "auto")
    fun ready(c: Context) = prefs(c).getBoolean("enabled", false) && canLocateAlways(c) && !paused(c)
    private fun pi(c: Context, k: Class<*>, code: Int) = PendingIntent.getBroadcast(c, code, Intent(c, k).setAction("com.ourdays.app.WAKE"), PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_MUTABLE)

    fun travelling(c: Context, why: String) {
        Log.d(c, "wake", "reason" to why, "mode" to mode(c), "ready" to ready(c), "already" to RecorderService.live)
        if (RecorderService.live) { RecorderService.nudge(why); return }
        if (!prefs(c).getBoolean("enabled", false) || paused(c) || !canLocate(c)) return
        if (!locationOn(c)) { askLocationOn(c); return }
        if (mode(c) == "ask" || !canLocateAlways(c)) { ask(c); return }
        if (!RecorderService.start(c, why)) ask(c)
    }
    private fun ask(c: Context) {
        Notify.channels(c)
        val go = PendingIntent.getForegroundService(c, 3, Intent(c, RecorderService::class.java).putExtra("why", "asked"), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        post(c, 2, NotificationCompat.Builder(c, CH_ASK).setContentTitle("Looks like you’re travelling").setContentText("Tap to record this trip.").setOnlyAlertOnce(true).setContentIntent(go).setAutoCancel(true).setTimeoutAfter(30 * 60_000L).addAction(0, "Record", go))
    }
    fun askLocationOn(c: Context) {
        val today = LocalDate.now().toString()
        if (prefs(c).getString("loc_asked", "") == today) return
        prefs(c).edit().putString("loc_asked", today).apply(); Notify.channels(c); Log.w(c, "phone_location_off")
        val go = PendingIntent.getActivity(c, 4, Intent(Settings.ACTION_LOCATION_SOURCE_SETTINGS).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK), PendingIntent.FLAG_IMMUTABLE)
        post(c, 3, NotificationCompat.Builder(c, CH_ASK).setContentTitle("Your phone’s location is off").setContentText("Turn it on to save your trips.").setContentIntent(go).setAutoCancel(true).addAction(0, "Turn on", go))
    }
    private fun post(c: Context, id: Int, b: NotificationCompat.Builder) { runCatching { c.getSystemService(NotificationManager::class.java).notify(id, b.setSmallIcon(R.drawable.ic_heart).setColor(themeColor(c)).build()) } }

    fun pause(c: Context, on: Boolean) {
        if (paused(c) == on) return
        prefs(c).edit().putBoolean("paused", on).commit()
        runCatching { Points.of(c).event(if (on) "pause" else "resume") }; Log.d(c, if (on) "pause" else "resume")
        if (on) {
            c.stopService(Intent(c, RecorderService::class.java)); disarm(c); Notify.channels(c)
            val go = PendingIntent.getBroadcast(c, 5, Intent(c, ActionReceiver::class.java).setAction("com.ourdays.app.RESUME"), PendingIntent.FLAG_IMMUTABLE)
            post(c, 4, NotificationCompat.Builder(c, CH_TRIP).setContentTitle("Recording is paused").setContentText("Nothing is saved until you resume.").setSilent(true).addAction(0, "Resume", go).setContentIntent(PendingIntent.getActivity(c, 1, Notify.open(c), PendingIntent.FLAG_IMMUTABLE)))
        } else { c.getSystemService(NotificationManager::class.java).cancel(4); arm(c, "resume") }
        Jobs.now(c, "pause")
    }
    /** Finds where the phone is, then waits for it to leave. */
    @SuppressLint("MissingPermission")
    fun arm(c: Context, why: String, done: () -> Unit = {}) {
        if (!prefs(c).getBoolean("enabled", false) || paused(c) || !canLocate(c)) { done(); return }
        vehicles(c)
        if (RecorderService.live) { done(); return }
        val use = { l: Location? ->
            if (l == null) Log.w(c, "arm_no_position", "why" to why)
            else {
                val far = away(c, l)
                Log.d(c, "arm", "why" to why, "moved_m" to far?.toInt(), "accuracy" to l.accuracy.toInt())
                val p = prefs(c); val rough = !l.hasAccuracy() || l.accuracy > 100f
                val gone = far != null && far > FENCE_M + 100 + l.accuracy + p.getFloat("fence_acc", 0f)
                if (why == "check" && gone) {
                    // still at the spot of the last check: the trip is over, so wait here instead of asking again
                    if (settled(c, l)) { saveStill(c, l); if (!rough) fence(c, l) }
                    else { p.edit().putFloat("chk_lat", l.latitude.toFloat()).putFloat("chk_lng", l.longitude.toFloat()).apply(); travelling(c, "moved") }
                } else if (why == "opened" && far != null) {
                    // a look at the app: record when the phone is already away, otherwise leave the circle alone
                    if (gone) travelling(c, "opened_away")
                } else if (why == "check" && far != null && far <= 60f && System.currentTimeMillis() - p.getLong("fence_at", 0) < 6 * 3_600_000L) {
                    // the circle is fine; setting it again would make it forget that the phone was inside
                } else {
                    if (far == null || why != "check") saveStill(c, l)
                    // a rough position must not move the circle away from the phone
                    if (rough && far != null && far <= FENCE_M + 100 + l.accuracy) fence(c, Location(l).apply { latitude = p.getFloat("fence_lat", 0f).toDouble(); longitude = p.getFloat("fence_lng", 0f).toDouble(); accuracy = p.getFloat("fence_acc", 0f) }) else fence(c, l)
                    // People often leave right after setup, Resume or a look at the app, before a new circle can notice. A quiet phone stops this by itself after ten minutes.
                    if (why != "check" && (gone || far == null && mode(c) != "ask")) travelling(c, if (gone) "opened_away" else "fresh")
                }
            }
            done()
        }
        if (hasPlay(c)) LocationServices.getFusedLocationProviderClient(c).getCurrentLocation(CurrentLocationRequest.Builder().setPriority(if (why == "check") Priority.PRIORITY_BALANCED_POWER_ACCURACY else Priority.PRIORITY_HIGH_ACCURACY).setDurationMillis(25_000).setMaxUpdateAgeMillis(if (why == "check") 60_000 else 30_000).build(), CancellationTokenSource().token).addOnSuccessListener { use(it) }.addOnFailureListener { Log.w(c, "position_failed", "why" to it.javaClass.simpleName); done() }
        else use((c.getSystemService(Context.LOCATION_SERVICE) as LocationManager).let { m -> m.getProviders(true).mapNotNull { p -> m.getLastKnownLocation(p) }.maxByOrNull { it.time } })
    }
    private fun saveStill(c: Context, l: Location) { if (l.hasAccuracy() && l.accuracy <= 200f) { runCatching { Points.of(c).add(l, "still", System.currentTimeMillis()) }; Jobs.now(c, "position") } }
    private fun settled(c: Context, l: Location): Boolean {
        val p = prefs(c); if (!p.contains("chk_lat")) return false
        val r = FloatArray(1); Location.distanceBetween(p.getFloat("chk_lat", 0f).toDouble(), p.getFloat("chk_lng", 0f).toDouble(), l.latitude, l.longitude, r); return r[0] <= FENCE_M + l.accuracy
    }
    private fun away(c: Context, l: Location): Float? {
        val p = prefs(c); if (!p.contains("fence_lat")) return null
        val r = FloatArray(1); Location.distanceBetween(p.getFloat("fence_lat", 0f).toDouble(), p.getFloat("fence_lng", 0f).toDouble(), l.latitude, l.longitude, r); return r[0]
    }
    @SuppressLint("MissingPermission")
    fun fence(c: Context, l: Location) {
        prefs(c).edit().putFloat("fence_lat", l.latitude.toFloat()).putFloat("fence_lng", l.longitude.toFloat()).putFloat("fence_acc", if (l.hasAccuracy() && l.accuracy > 100f) l.accuracy else 0f).putLong("fence_at", System.currentTimeMillis()).remove("chk_lat").apply()
        if (!hasPlay(c) || !canLocateAlways(c)) { Log.w(c, "geofence_skipped", "play_services" to hasPlay(c), "always" to canLocateAlways(c)); return }
        val g = Geofence.Builder().setRequestId("here").setCircularRegion(l.latitude, l.longitude, FENCE_M).setExpirationDuration(Geofence.NEVER_EXPIRE).setTransitionTypes(Geofence.GEOFENCE_TRANSITION_EXIT).setNotificationResponsiveness(0).build()
        LocationServices.getGeofencingClient(c).addGeofences(// also fires when the first look already finds the phone outside, which happens after a short stop
            GeofencingRequest.Builder().setInitialTrigger(GeofencingRequest.INITIAL_TRIGGER_EXIT).addGeofence(g).build(), pi(c, FenceReceiver::class.java, 10))
            .addOnSuccessListener { Log.d(c, "geofence_set", "radius" to FENCE_M.toInt()) }.addOnFailureListener { Log.w(c, "geofence_failed", "why" to it.message?.take(60)) }
    }
    @SuppressLint("MissingPermission")
    private fun vehicles(c: Context) {
        if (!hasPlay(c) || !has(c, android.Manifest.permission.ACTIVITY_RECOGNITION)) return
        val t = listOf(DetectedActivity.IN_VEHICLE, DetectedActivity.ON_BICYCLE).map { ActivityTransition.Builder().setActivityType(it).setActivityTransition(ActivityTransition.ACTIVITY_TRANSITION_ENTER).build() }
        ActivityRecognition.getClient(c).requestActivityTransitionUpdates(ActivityTransitionRequest(t), pi(c, VehicleReceiver::class.java, 11)).addOnFailureListener { Log.w(c, "vehicle_watch_failed", "why" to it.message?.take(60)) }
    }
    @SuppressLint("MissingPermission")
    private fun disarm(c: Context) { runCatching { LocationServices.getGeofencingClient(c).removeGeofences(pi(c, FenceReceiver::class.java, 10)); ActivityRecognition.getClient(c).removeActivityTransitionUpdates(pi(c, VehicleReceiver::class.java, 11)) }; prefs(c).edit().remove("fence_lat").remove("fence_lng").apply() }
}

class FenceReceiver : BroadcastReceiver() {
    override fun onReceive(c: Context, i: Intent) {
        val e = GeofencingEvent.fromIntent(i)
        if (e != null && e.hasError()) { Log.w(c, "geofence_error", "code" to e.errorCode); Jobs.now(c, "geofence_error"); return }
        Log.d(c, "geofence_left"); Wake.travelling(c, "geofence")
    }
}
class VehicleReceiver : BroadcastReceiver() {
    override fun onReceive(c: Context, i: Intent) {
        val r = if (ActivityTransitionResult.hasResult(i)) ActivityTransitionResult.extractResult(i) else null
        val e = r?.transitionEvents?.lastOrNull()
        if (r != null && e?.transitionType != ActivityTransition.ACTIVITY_TRANSITION_ENTER) return
        Log.d(c, "vehicle_detected", "activity" to e?.activityType); Wake.travelling(c, "vehicle")
    }
}
class ActionReceiver : BroadcastReceiver() {
    override fun onReceive(c: Context, i: Intent) { when (i.action) { RecorderService.PAUSE -> Wake.pause(c, true); "com.ourdays.app.RESUME" -> Wake.pause(c, false) } }
}
/** Android forgets geofences after a restart or an update. */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(c: Context, i: Intent) {
        if (i.action !in listOf(Intent.ACTION_BOOT_COMPLETED, Intent.ACTION_MY_PACKAGE_REPLACED)) return
        Log.d(c, "restarted", "why" to i.action?.substringAfterLast('.')); Health.exits(c); Jobs.periodic(c)
        if (prefs(c).getBoolean("recording", false)) { prefs(c).edit().putBoolean("recording", false).apply(); if (Wake.ready(c) && RecorderService.start(c, "restart")) return }
        val p = goAsync(); val once = java.util.concurrent.atomic.AtomicBoolean()
        val end = { if (once.compareAndSet(false, true)) p.finish() }
        Handler(Looper.getMainLooper()).postDelayed({ end() }, 9_000)
        Wake.arm(c, "restart") { end() }
    }
}

object Jobs {
    fun periodic(c: Context) = WorkManager.getInstance(c).enqueueUniquePeriodicWork("check", ExistingPeriodicWorkPolicy.KEEP, PeriodicWorkRequestBuilder<PrepareWorker>(15, TimeUnit.MINUTES).setInputData(workDataOf("why" to "check")).build())
    /** Just after the light watch ends, look a few times more often. */
    fun soon(c: Context) { for (m in longArrayOf(10, 13)) WorkManager.getInstance(c).enqueueUniqueWork("soon$m", ExistingWorkPolicy.REPLACE, OneTimeWorkRequestBuilder<PrepareWorker>().setInitialDelay(m, TimeUnit.MINUTES).build()) }
    fun now(c: Context, why: String) { WorkManager.getInstance(c).enqueueUniqueWork("prepare", ExistingWorkPolicy.APPEND_OR_REPLACE, OneTimeWorkRequestBuilder<PrepareWorker>().setInputData(workDataOf("why" to why)).setInitialDelay(2, TimeUnit.SECONDS).build()) }
}

/** Gets the day ready with no screen open: new points, photos, sync, words. */
class PrepareWorker(c: Context, p: WorkerParameters) : Worker(c, p) {
    override fun doWork(): Result {
        val c = applicationContext; val why = inputData.getString("why") ?: "check"; val pr = prefs(c); val now = System.currentTimeMillis()
        if (!pr.getBoolean("enabled", false)) return Result.success()
        Health.exits(c)
        if (why == "check") {
            Health.mark(c, if (RecorderService.live) "recording" else "asleep")
            if (!locationOn(c) && !Wake.paused(c)) Wake.askLocationOn(c)
            val l = java.util.concurrent.CountDownLatch(1); Wake.arm(c, "check") { l.countDown() }; l.await(35, TimeUnit.SECONDS)
            runCatching { Update.auto(c) }.onFailure { Log.w(c, "update_failed", "why" to it.message?.take(80)) }
        }
        val due = why != "check" || Points.of(c).waiting() > 0 || now - pr.getLong("prepared", 0) > 55 * 60_000
        if (!due) return Result.success()
        return try {
            photos(c)
            val r = Native.call(c, "prepare", JSONObject().put("tz", tzMinutes()).put("wifi", !(c.getSystemService(ConnectivityManager::class.java).isActiveNetworkMetered)))
            pr.edit().putLong("prepared", now).apply()
            Log.d(c, "background_ready", "why" to why, "ok" to r.has("ok"), "ms" to System.currentTimeMillis() - now)
            Result.success()
        } catch (e: Throwable) { Log.w(c, "background_failed", "why" to e.javaClass.simpleName); Result.success() }
    }
    companion object {
        @Synchronized fun photos(c: Context): Int {
            if (!Photos.allowed(c)) return 0
            val known = Native.call(c, "photos_known").optJSONArray("ok") ?: JSONArray(); val s = HashSet<String>(); for (i in 0 until known.length()) s.add(known.getString(i))
            val list = Photos.scan(c, s); if (list.length() == 0) return 0
            return Native.call(c, "photos_add", JSONObject().put("photos", list)).optJSONObject("ok")?.optInt("added") ?: 0
        }
    }
}
