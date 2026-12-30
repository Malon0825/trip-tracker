package com.ourdays.app

import android.os.Bundle
import android.view.View
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  companion object { @Volatile var top = 0; @Volatile var bottom = 0; @Volatile var shown = false }
  override fun onStart() { super.onStart(); shown = true }
  override fun onStop() { super.onStop(); shown = false; Icon.apply(applicationContext) }
  // Back on the first screen hides the app. Closing the page can crash old web views, and that would also stop a recording.
  override fun finish() { if (isTaskRoot) moveTaskToBack(true) else super.finish() }
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    // The page draws behind the bars. The keyboard pushes it up, so the field you type in stays visible.
    ViewCompat.setOnApplyWindowInsetsListener(findViewById<View>(android.R.id.content)) { v, i ->
      val b = i.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()); val k = i.getInsets(WindowInsetsCompat.Type.ime()).bottom; val d = resources.displayMetrics.density
      top = (b.top / d).toInt(); bottom = if (k > 0) 0 else (b.bottom / d).toInt(); v.setPadding(b.left, 0, b.right, k); i
    }
  }
}
