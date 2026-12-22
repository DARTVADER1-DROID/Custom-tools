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
import kotlin.math.max

class OverlayService : Service() {
    private lateinit var windowManager: WindowManager
    private var overlay: ZoneView? = null
    private var params: WindowManager.LayoutParams? = null
    override fun onCreate() {
        super.onCreate()
        windowManager = getSystemService(WINDOW_SERVICE) as WindowManager
        overlay = ZoneView()
        params = WindowManager.LayoutParams(
            WindowManager.LayoutParams.MATCH_PARENT, WindowManager.LayoutParams.MATCH_PARENT,
            WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,
            PixelFormat.TRANSLUCENT
        ).apply { gravity = Gravity.TOP or Gravity.START }
        windowManager.addView(overlay, params)
    }
    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        setEditing(intent?.action != "LOCK")
        return START_STICKY
    }
    private fun setEditing(editing: Boolean) {
        val p=params ?: return
        p.flags = WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN
        if (!editing) p.flags = p.flags or WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE
        overlay?.let { windowManager.updateViewLayout(it,p) }
    }
    override fun onDestroy() {
        overlay?.let { windowManager.removeView(it) }; overlay = null; params = null
        super.onDestroy()
    }
    override fun onBind(intent: Intent?): IBinder? = null

    inner class ZoneView : View(this@OverlayService) {
        private val prefs = getSharedPreferences("zones", MODE_PRIVATE)
        private val paint = Paint(Paint.ANTI_ALIAS_FLAG)
        private var zone = RectF(prefs.getFloat("x", .40f), prefs.getFloat("y", .42f),
            prefs.getFloat("x", .40f) + prefs.getFloat("w", .48f),
            prefs.getFloat("y", .42f) + prefs.getFloat("h", .30f))
        private var outputX = prefs.getFloat("ox", .18f)
        private var outputY = prefs.getFloat("oy", .78f)
        private var drag = 0
        private var lastX = 0f
        private var lastY = 0f
        override fun onDraw(canvas: Canvas) {
            super.onDraw(canvas)
            val r = RectF(zone.left * width, zone.top * height, zone.right * width, zone.bottom * height)
            paint.style = Paint.Style.STROKE; paint.strokeWidth = 4f; paint.color = Color.GREEN
            canvas.drawRect(r.left - 5f, r.top - 5f, r.right + 5f, r.bottom + 5f, paint)
            paint.style = Paint.Style.FILL; canvas.drawCircle(r.right, r.bottom, 18f, paint)
            paint.color = Color.CYAN; canvas.drawCircle(outputX * width, outputY * height, 22f, paint)
            paint.color = Color.WHITE; paint.textSize = 28f
            canvas.drawText("DETECTION ZONE", r.left, max(32f, r.top - 12f), paint)
            canvas.drawText("OUTPUT", outputX * width + 24f, outputY * height, paint)
        }
        override fun onTouchEvent(event: MotionEvent): Boolean {
            val x = event.x / max(1, width); val y = event.y / max(1, height)
            when (event.action) {
                MotionEvent.ACTION_DOWN -> {
                    lastX = x; lastY = y
                    drag = when {
                        kotlin.math.hypot(((x-outputX)*width).toDouble(), ((y-outputY)*height).toDouble()) < 48 -> 3
                        kotlin.math.hypot(((x-zone.right)*width).toDouble(), ((y-zone.bottom)*height).toDouble()) < 48 -> 2
                        x in zone.left..zone.right && y in zone.top..zone.bottom -> 1
                        else -> 0
                    }
                    return drag != 0
                }
                MotionEvent.ACTION_MOVE -> {
                    val dx=x-lastX; val dy=y-lastY
                    when(drag) {
                        1 -> { val w=zone.width(); val h=zone.height(); val nx=(zone.left+dx).coerceIn(0f,1f-w); val ny=(zone.top+dy).coerceIn(0f,1f-h); zone.set(nx,ny,nx+w,ny+h) }
                        2 -> { zone.right=(zone.right+dx).coerceIn(zone.left+.06f,1f); zone.bottom=(zone.bottom+dy).coerceIn(zone.top+.06f,1f) }
                        3 -> { outputX=(outputX+dx).coerceIn(0f,1f); outputY=(outputY+dy).coerceIn(0f,1f) }
                    }
                    lastX=x; lastY=y; invalidate(); return drag!=0
                }
                MotionEvent.ACTION_UP -> {
                    prefs.edit().putFloat("x",zone.left).putFloat("y",zone.top)
                        .putFloat("w",zone.width()).putFloat("h",zone.height())
                        .putFloat("ox",outputX).putFloat("oy",outputY).apply()
                    val handled=drag!=0; drag=0; return handled
                }
            }
            return false
        }
    }
}
