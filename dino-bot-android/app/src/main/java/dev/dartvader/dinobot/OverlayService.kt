package dev.dartvader.dinobot

import android.app.Service
import android.content.Intent
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.PixelFormat
import android.graphics.RectF
import android.os.IBinder
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.WindowManager
import kotlin.math.hypot

class OverlayService : Service() {
    private lateinit var wm: WindowManager
    private var zoneView: ZoneView? = null
    private lateinit var params: WindowManager.LayoutParams

    override fun onCreate() {
        super.onCreate()
        wm = getSystemService(WINDOW_SERVICE) as WindowManager
        zoneView = ZoneView()
        params = WindowManager.LayoutParams(
            WindowManager.LayoutParams.MATCH_PARENT,
            WindowManager.LayoutParams.MATCH_PARENT,
            WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,
            PixelFormat.TRANSLUCENT
        ).apply { gravity = Gravity.TOP or Gravity.START }
        wm.addView(zoneView, params)
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val editing = intent?.action != ACTION_LOCK
        params.flags = WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN
        if (!editing) params.flags = params.flags or WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE
        zoneView?.let {\n            it.visibility = if (editing) View.VISIBLE else View.GONE\n            wm.updateViewLayout(it, params)\n            it.invalidate()\n        }
        return START_STICKY
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onDestroy() {
        zoneView?.let { wm.removeView(it) }
        zoneView = null
        super.onDestroy()
    }

    inner class ZoneView : View(this@OverlayService) {
        private val prefs = getSharedPreferences(PREFS, MODE_PRIVATE)
        private val paint = Paint(Paint.ANTI_ALIAS_FLAG)
        private var zone = RectF(
            prefs.getFloat("zx", .34f), prefs.getFloat("zy", .40f),
            prefs.getFloat("zx", .34f) + prefs.getFloat("zw", .54f),
            prefs.getFloat("zy", .40f) + prefs.getFloat("zh", .34f)
        )
        private var outX = prefs.getFloat("ox", .15f)
        private var outY = prefs.getFloat("oy", .80f)
        private var dinoX = prefs.getFloat("dx", .18f)
        private var dragMode = 0
        private var lastX = 0f
        private var lastY = 0f

        override fun onDraw(canvas: Canvas) {
            super.onDraw(canvas)
            val r = RectF(zone.left * width, zone.top * height, zone.right * width, zone.bottom * height)
            paint.style = Paint.Style.STROKE
            paint.strokeWidth = 4f
            paint.color = Color.GREEN
            canvas.drawRect(r, paint)
            paint.style = Paint.Style.FILL
            paint.color = Color.GREEN
            canvas.drawCircle(r.right, r.bottom, 18f, paint)
            paint.color = Color.CYAN
            canvas.drawCircle(outX * width, outY * height, 22f, paint)
            paint.color = Color.YELLOW
            canvas.drawLine(dinoX * width, r.top, dinoX * width, r.bottom, paint)
            canvas.drawCircle(dinoX * width, r.bottom + 24f, 12f, paint)
            paint.color = Color.WHITE
            paint.textSize = 25f
            canvas.drawText("DETECTION ZONE", r.left, (r.top - 12f).coerceAtLeast(30f), paint)
            canvas.drawText("OUTPUT", outX * width + 25f, outY * height, paint)
            canvas.drawText("DINO X", dinoX * width + 12f, r.bottom + 28f, paint)
        }

        override fun onTouchEvent(event: MotionEvent): Boolean {
            val x = event.x / width.coerceAtLeast(1)
            val y = event.y / height.coerceAtLeast(1)
            when (event.action) {
                MotionEvent.ACTION_DOWN -> {
                    lastX = x; lastY = y
                    dragMode = when {
                        hypot(((x - outX) * width).toDouble(), ((y - outY) * height).toDouble()) < 48 -> 3
                        hypot(((x - dinoX) * width).toDouble(), ((y - zone.bottom) * height).toDouble()) < 48 -> 4
                        hypot(((x - zone.right) * width).toDouble(), ((y - zone.bottom) * height).toDouble()) < 48 -> 2
                        x in zone.left..zone.right && y in zone.top..zone.bottom -> 1
                        else -> 0
                    }
                    return dragMode != 0
                }
                MotionEvent.ACTION_MOVE -> {
                    val dx = x - lastX
                    val dy = y - lastY
                    when (dragMode) {
                        1 -> {
                            val w = zone.width(); val h = zone.height()
                            val nx = (zone.left + dx).coerceIn(0f, 1f - w)
                            val ny = (zone.top + dy).coerceIn(0f, 1f - h)
                            zone.set(nx, ny, nx + w, ny + h)
                        }
                        2 -> {
                            zone.right = (zone.right + dx).coerceIn(zone.left + .06f, 1f)
                            zone.bottom = (zone.bottom + dy).coerceIn(zone.top + .06f, 1f)
                        }
                        3 -> { outX = (outX + dx).coerceIn(0f, 1f); outY = (outY + dy).coerceIn(0f, 1f) }
                        4 -> dinoX = (dinoX + dx).coerceIn(0f, 1f)
                    }
                    lastX = x; lastY = y
                    invalidate()
                    return dragMode != 0
                }
                MotionEvent.ACTION_UP -> {
                    prefs.edit().putFloat("zx", zone.left).putFloat("zy", zone.top)
                        .putFloat("zw", zone.width()).putFloat("zh", zone.height())
                        .putFloat("ox", outX).putFloat("oy", outY).putFloat("dx", dinoX).apply()
                    val handled = dragMode != 0
                    dragMode = 0
                    return handled
                }
            }
            return false
        }
    }

    companion object {
        const val PREFS = "dino_bot_zones"
        const val ACTION_LOCK = "LOCK"
        const val ACTION_EDIT = "EDIT"
    }
}
