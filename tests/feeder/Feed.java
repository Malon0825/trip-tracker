package com.ourdays.testfeeder;
import android.app.*; import android.content.*; import android.location.*; import android.os.*;
/** Test only. Keeps the phone's location moving, the way Wi-Fi, cell towers or a maps app do on a real phone. */
public class Feed extends Service {
  final LocationListener l = new LocationListener() { public void onLocationChanged(Location x) {} public void onProviderEnabled(String p) {} public void onProviderDisabled(String p) {} public void onStatusChanged(String p, int s, Bundle b) {} };
  public IBinder onBind(Intent i) { return null; }
  public int onStartCommand(Intent i, int f, int id) {
    getSystemService(NotificationManager.class).createNotificationChannel(new NotificationChannel("f", "f", NotificationManager.IMPORTANCE_MIN));
    startForeground(1, new Notification.Builder(this, "f").setSmallIcon(android.R.drawable.ic_menu_compass).setContentTitle("feeder").build());
    LocationManager m = getSystemService(LocationManager.class);
    for (String p : new String[]{"fused", "gps"}) try { m.requestLocationUpdates(p, 5000, 0, l, Looper.getMainLooper()); } catch (Exception e) { android.util.Log.w("feeder", p + " " + e); }
    return START_STICKY;
  }
}
