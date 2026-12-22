package dev.dartvader.dinobot

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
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
import android.os.HandlerThread
import android.os.IBinder
import android.os.Looper
import android.os.Process
import android.util.DisplayMetrics
import android.view.WindowManager

class CaptureService : Service() {
    private var projection: MediaProjection? = null
    private var virtualDisplay: VirtualDisplay? = null
    private var reader: ImageReader? = null
    private var frameThread: HandlerThread? = null
    private val engine = ObstacleEngine()
    private var lastFrameAt = 0L

    private val projectionCallback = object : MediaProjection.Callback() {
        override fun onStop() { stopSelf() }
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == ACTION_STOP) {
            stopCapture()
            stopSelf()
            startService(Intent(this, OverlayService::class.java).setAction(OverlayService.ACTION_DETECTION_STOPPED))
            return START_NOT_STICKY
        }
        val data = intent?.getParcelableExtra<Intent>(EXTRA_PROJECTION_DATA) ?: run {
            stopSelf()
            return START_NOT_STICKY
        }
        val resultCode = intent.getIntExtra(EXTRA_RESULT_CODE, 0)
        startForeground(NOTIFICATION_ID, notification())
        val manager = getSystemService(MEDIA_PROJECTION_SERVICE) as MediaProjectionManager
        projection = manager.getMediaProjection(resultCode, data)
        projection?.registerCallback(projectionCallback, Handler(Looper.getMainLooper()))
        startCapture()
        return START_NOT_STICKY
    }

    @Suppress("DEPRECATION")
    private fun startCapture() {
        val metrics = DisplayMetrics()
        (getSystemService(WINDOW_SERVICE) as WindowManager).defaultDisplay.getRealMetrics(metrics)
        val width = metrics.widthPixels
        val height = metrics.heightPixels
        val density = metrics.densityDpi
        reader = ImageReader.newInstance(width, height, PixelFormat.RGBA_8888, 2)
        frameThread = HandlerThread("DinoBotVision", Process.THREAD_PRIORITY_DISPLAY).also { it.start() }
        val handler = Handler(frameThread!!.looper)
        reader?.setOnImageAvailableListener({ source ->
            val image = source.acquireLatestImage() ?: return@setOnImageAvailableListener
            try {
                val plane = image.planes[0]
                val buffer = plane.buffer
                val pixelStride = plane.pixelStride
                val rowStride = plane.rowStride
                val rowPixels = rowStride / pixelStride
                val bytes = ByteArray(buffer.remaining())
                buffer.get(bytes)
                val pixels = IntArray(rowPixels * height)
                for (y in 0 until height) {
                    var offset = y * rowStride
                    val rowBase = y * rowPixels
                    for (x in 0 until rowPixels) {
                        if (offset + 3 >= bytes.size) break
                        val r = bytes[offset].toInt() and 255
                        val g = bytes[offset + 1].toInt() and 255
                        val b = bytes[offset + 2].toInt() and 255
                        val a = bytes[offset + 3].toInt() and 255
                        pixels[rowBase + x] = (a shl 24) or (r shl 16) or (g shl 8) or b
                        offset += pixelStride
                    }
                }
                val prefs = getSharedPreferences(OverlayService.PREFS, Context.MODE_PRIVATE)
                val zx = (prefs.getFloat("zx", .34f) * width).toInt()
                val zy = (prefs.getFloat("zy", .40f) * height).toInt()
                val zw = (prefs.getFloat("zw", .54f) * width).toInt()
                val zh = (prefs.getFloat("zh", .34f) * height).toInt()
                val collisionX = (prefs.getFloat("dx", .18f) * width).toInt()
                val outputX = prefs.getFloat("ox", .15f) * width
                val outputY = prefs.getFloat("oy", .80f) * height
                val now = System.currentTimeMillis()
                if (now - lastFrameAt >= 33L) {
                    lastFrameAt = now
                    val result = engine.analyze(pixels, rowPixels, width, height, zx, zy, zw, zh, collisionX, now)
                    if (result.action != ObstacleEngine.Action.NONE) {
                        BotAccessibilityService.send(result.action, outputX, outputY, if (result.action == ObstacleEngine.Action.DUCK) 190L else 65L)
                    }
                }
            } finally {
                image.close()
            }
        }, handler)
        virtualDisplay = projection?.createVirtualDisplay(
            "DinoBotScreen", width, height, density,
            DisplayManager.VIRTUAL_DISPLAY_FLAG_AUTO_MIRROR, reader?.surface, null, handler
        )
    }

    @Suppress("DEPRECATION")
    private fun notification(): Notification {
        val manager = getSystemService(NOTIFICATION_SERVICE) as NotificationManager
        if (Build.VERSION.SDK_INT >= 26) {
            manager.createNotificationChannel(NotificationChannel(CHANNEL, "Dino Bot capture", NotificationManager.IMPORTANCE_LOW))
        }
        val stopIntent = Intent(this, CaptureService::class.java).setAction(ACTION_STOP)
        val stopPendingIntent = PendingIntent.getService(
            this, 43, stopIntent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        val builder = if (Build.VERSION.SDK_INT >= 26) Notification.Builder(this, CHANNEL) else Notification.Builder(this)
        return builder.setContentTitle("Dino Bot is analysing the screen")
            .setContentText("Screen capture is active. Use STOP here or in the floating controller.")
            .setSmallIcon(android.R.drawable.ic_media_play)
            .addAction(android.R.drawable.ic_media_pause, "STOP DETECTION", stopPendingIntent)
            .build()
    }

    private fun stopCapture() {
        virtualDisplay?.release()
        reader?.close()
        frameThread?.quitSafely()
        projection?.unregisterCallback(projectionCallback)
        projection?.stop()
        virtualDisplay = null
        reader = null
        projection = null
        frameThread = null
        engine.reset()
    }

    override fun onDestroy() {
        stopCapture()
        startService(Intent(this, OverlayService::class.java).setAction(OverlayService.ACTION_DETECTION_STOPPED))
        super.onDestroy()
    }

    companion object {
        const val EXTRA_RESULT_CODE = "resultCode"
        const val EXTRA_PROJECTION_DATA = "projectionData"
        const val ACTION_STOP = "dev.dartvader.dinobot.STOP_CAPTURE"
        private const val NOTIFICATION_ID = 42
        private const val CHANNEL = "dino_bot_capture"
    }
}
