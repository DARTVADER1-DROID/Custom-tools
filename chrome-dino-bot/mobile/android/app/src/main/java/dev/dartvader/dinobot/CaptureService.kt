package dev.dartvader.dinobot

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.graphics.PixelFormat
import android.hardware.display.DisplayManager
import android.hardware.display.VirtualDisplay
import android.media.ImageReader
import android.media.projection.MediaProjection
import android.media.projection.MediaProjectionManager
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.HandlerThread
import android.os.Process
import android.util.DisplayMetrics
import android.view.WindowManager

class CaptureService : Service() {
    private var projection: MediaProjection? = null
    private var display: VirtualDisplay? = null
    private var reader: ImageReader? = null
    private var lastActionAt = 0L
    private var frameThread: HandlerThread? = null
    private val projectionCallback = object : MediaProjection.Callback() {
        override fun onStop() { stopSelf() }
    }
    override fun onBind(intent: Intent?): IBinder? = null
    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        startForeground(7, notification())
        val code = intent?.getIntExtra("resultCode", 0) ?: 0
        @Suppress("DEPRECATION")
        val data = intent?.getParcelableExtra<Intent>("projectionData") ?: return START_NOT_STICKY
        val manager = getSystemService(MEDIA_PROJECTION_SERVICE) as MediaProjectionManager
        projection = manager.getMediaProjection(code, data)
        projection?.registerCallback(projectionCallback, Handler(Looper.getMainLooper()))
        startCapture()
        return START_NOT_STICKY
    }
    @Suppress("DEPRECATION")
    private fun notification(): Notification {
        val manager = getSystemService(NOTIFICATION_SERVICE) as NotificationManager
        if (Build.VERSION.SDK_INT >= 26) manager.createNotificationChannel(NotificationChannel("dinobot", "Dino Bot", NotificationManager.IMPORTANCE_LOW))
        val builder = if (Build.VERSION.SDK_INT >= 26) Notification.Builder(this, "dinobot") else Notification.Builder(this)
        return builder.setContentTitle("Dino Bot active").setSmallIcon(android.R.drawable.ic_media_play).build()
    }
    @Suppress("DEPRECATION")
    private fun startCapture() {
        val metrics = DisplayMetrics()
        (getSystemService(WINDOW_SERVICE) as WindowManager).defaultDisplay.getRealMetrics(metrics)
        val w=metrics.widthPixels; val h=metrics.heightPixels; val density=metrics.densityDpi
        reader=ImageReader.newInstance(w,h,PixelFormat.RGBA_8888,2)
        frameThread = HandlerThread("DinoBotFrames", Process.THREAD_PRIORITY_DISPLAY).also { it.start() }
        val frameHandler = Handler(frameThread!!.looper)
        reader?.setOnImageAvailableListener({ source ->
            val image=source.acquireLatestImage() ?: return@setOnImageAvailableListener
            try {
                val plane=image.planes[0]; val buffer=plane.buffer
                val pixelStride=plane.pixelStride; val rowStride=plane.rowStride
                val rowPixels=rowStride/pixelStride
                val bytes=ByteArray(buffer.remaining()); buffer.get(bytes)
                val pixels=IntArray(rowPixels*h)
                for(y in 0 until h) for(x in 0 until rowPixels) {
                    val i=y*rowStride+x*pixelStride
                    if(i+3<bytes.size) pixels[y*rowPixels+x]=((bytes[i+3].toInt() and 255) shl 24) or
                        ((bytes[i].toInt() and 255) shl 16) or ((bytes[i+1].toInt() and 255) shl 8) or (bytes[i+2].toInt() and 255)
                }
                val prefs=getSharedPreferences("zones",Context.MODE_PRIVATE)
                val zx=(prefs.getFloat("x",.40f)*w).toInt(); val zy=(prefs.getFloat("y",.42f)*h).toInt()
                val zw=(prefs.getFloat("w",.48f)*w).toInt(); val zh=(prefs.getFloat("h",.30f)*h).toInt()
                val action=NativeBridge.analyze(pixels,w,h,rowPixels,zx,zy,zw,zh)
                val now=System.currentTimeMillis()
                if(action!=0 && now-lastActionAt>240) {
                    lastActionAt=now
                    BotAccessibilityService.send(action,prefs.getFloat("ox",.18f)*w,prefs.getFloat("oy",.78f)*h)
                }
            } finally { image.close() }
        }, frameHandler)
        display=projection?.createVirtualDisplay("DinoBotCapture",w,h,density,DisplayManager.VIRTUAL_DISPLAY_FLAG_AUTO_MIRROR,reader?.surface,null,null)
    }
    override fun onDestroy() {
        display?.release(); reader?.close(); frameThread?.quitSafely(); frameThread=null; projection?.unregisterCallback(projectionCallback); projection?.stop()
        display=null; reader=null; projection=null
        super.onDestroy()
    }
}
