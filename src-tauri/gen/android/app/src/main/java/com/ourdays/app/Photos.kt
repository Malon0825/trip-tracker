package com.ourdays.app

import android.Manifest
import android.content.ContentUris
import android.content.Context
import android.graphics.Bitmap
import android.graphics.ImageDecoder
import android.net.Uri
import android.os.Build
import android.provider.MediaStore
import androidx.exifinterface.media.ExifInterface
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.text.SimpleDateFormat
import java.util.Locale

/** Finds photos from the normal camera app and keeps a small copy. The originals are never changed. */
object Photos {
    private const val SIZE = 1280
    private fun perm() = if (Build.VERSION.SDK_INT >= 33) Manifest.permission.READ_MEDIA_IMAGES else Manifest.permission.READ_EXTERNAL_STORAGE
    fun allowed(c: Context) = has(c, perm())
    fun permissions() = if (Build.VERSION.SDK_INT >= 33) arrayOf(perm(), Manifest.permission.ACCESS_MEDIA_LOCATION) else arrayOf(perm(), Manifest.permission.ACCESS_MEDIA_LOCATION)
    private fun ident(id: Long, t: Long) = "$id-$t"

    fun scan(c: Context, known: Set<String>): JSONArray {
        val out = JSONArray(); val from = prefs(c).getLong("photos_from", System.currentTimeMillis())
        val cols = arrayOf(MediaStore.Images.Media._ID, MediaStore.Images.Media.DATE_TAKEN, MediaStore.Images.Media.RELATIVE_PATH, MediaStore.Images.Media.DISPLAY_NAME)
        // the camera folder only: screenshots, downloads and chat images live elsewhere
        c.contentResolver.query(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, cols, "${MediaStore.Images.Media.RELATIVE_PATH} LIKE 'DCIM/%' AND ${MediaStore.Images.Media.DATE_TAKEN}>=? AND ${MediaStore.Images.Media.IS_PENDING}=0", arrayOf("$from"), "${MediaStore.Images.Media.DATE_TAKEN} DESC")?.use { q ->
            while (q.moveToNext() && out.length() < 60) {
                val id = q.getLong(0); val t = q.getLong(1); val path = q.getString(2) ?: ""; val name = q.getString(3) ?: ""
                if (path.contains("screenshot", true) || name.startsWith("screenshot", true) || path.contains("whatsapp", true)) continue
                if (known.any { it.endsWith("-" + ident(id, t / 1000)) }) continue
                add(c, ContentUris.withAppendedId(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, id), ident(id, t / 1000), t, out)
            }
        }
        return out
    }
    /** Photos picked by hand, used when gallery access is off. */
    fun picked(c: Context, uris: List<Uri>): JSONArray {
        val out = JSONArray()
        for (u in uris) {
            val t = runCatching { c.contentResolver.openInputStream(u)?.use { taken(ExifInterface(it)) } }.getOrNull()
                ?: runCatching { c.contentResolver.query(u, arrayOf(MediaStore.Images.Media.DATE_TAKEN), null, null, null)?.use { q -> if (q.moveToFirst() && !q.isNull(0)) q.getLong(0) else null } }.getOrNull()
            if (t == null || t <= 0) { Log.w(c, "picked_without_time"); continue }
            add(c, u, ident((u.lastPathSegment ?: "0").hashCode().toLong() and 0xffffffffL, t / 1000), t, out)
        }
        return out
    }
    private fun taken(x: ExifInterface): Long? {
        val s = x.getAttribute(ExifInterface.TAG_DATETIME_ORIGINAL) ?: x.getAttribute(ExifInterface.TAG_DATETIME) ?: return null
        val z = x.getAttribute(ExifInterface.TAG_OFFSET_TIME_ORIGINAL)
        return runCatching { if (z != null) SimpleDateFormat("yyyy:MM:dd HH:mm:ssXXX", Locale.US).parse(s + z)?.time else SimpleDateFormat("yyyy:MM:dd HH:mm:ss", Locale.US).parse(s)?.time }.getOrNull()
    }
    private fun add(c: Context, u: Uri, id: String, t: Long, out: JSONArray) {
        try {
            val o = JSONObject().put("id", id).put("t", t / 1000).put("file", "${prefs(c).getString("theme", "red")}-$id.jpg")
            val src = if (has(c, Manifest.permission.ACCESS_MEDIA_LOCATION) && u.authority == MediaStore.AUTHORITY) runCatching { MediaStore.setRequireOriginal(u) }.getOrDefault(u) else u
            runCatching { c.contentResolver.openInputStream(src)?.use { s -> ExifInterface(s).latLong?.let { if (it[0] != 0.0 || it[1] != 0.0) o.put("lat", it[0]).put("lng", it[1]) } } }
            val b = ImageDecoder.decodeBitmap(ImageDecoder.createSource(c.contentResolver, u)) { d, info, _ ->
                val m = maxOf(info.size.width, info.size.height); if (m > SIZE) d.setTargetSize(maxOf(1, info.size.width * SIZE / m), maxOf(1, info.size.height * SIZE / m)); d.allocator = ImageDecoder.ALLOCATOR_SOFTWARE
            }
            val dir = File(c.dataDir, "photos").apply { mkdirs() }; val f = File(dir, o.getString("file")); val tmp = File(dir, "$id.part")
            tmp.outputStream().use { b.compress(Bitmap.CompressFormat.JPEG, 82, it) }; tmp.renameTo(f); b.recycle()
            out.put(o)
        } catch (e: Exception) { Log.w(c, "picture_unreadable", "why" to e.javaClass.simpleName) }
    }
}
