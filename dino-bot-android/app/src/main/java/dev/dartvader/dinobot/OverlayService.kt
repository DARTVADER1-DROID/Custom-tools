package dev.dartvader.dinobot

import android.app.Service
import android.content.Intent
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.PixelFormat
import android.graphics.RectF
import android.graphics.drawable.GradientDrawable
import android.os.IBinder
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.WindowManager
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import kotlin.math.hypot

class OverlayService : Service() {
    private lateinit var wm: WindowManager
    private var zoneView: ZoneView? = null
    private var controls: LinearLayout? = null
    private lateinit var zoneParams: WindowManager.LayoutParams
    private lateinit var controlsParams: WindowManager.LayoutParams
    private var detecting = false

    override fun onCreate() {
        super.onCreate()
        wm = getSystemService(WINDOW_SERVICE) as WindowManager

        zoneView = ZoneView()
        zoneParams = WindowManager.LayoutParams(
            WindowManager.LayoutParams.MATCH_PARENT,
            WindowManager.LayoutParams.MATCH_PARENT,
            WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,
            PixelFormat.TRANSLUCENT
        ).apply { gravity = Gravity.TOP or Gravity.START }
        wm.addView(zoneView, zoneParams)

        createControls()
    }

    private fun createControls() {
        val panel = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(8, 8, 8, 8)
            background = GradientDrawable().apply {
                setColor(Color.argb(235, 25, 30, 38))
                cornerRadius = 18f
                setStroke(2, Color.WHITE)
            }
        }
        panel.addView(TextView(this).apply {
            text = "DINO BOT"
            setTextColor(Color.WHITE)
            textSize = 12f
            setPadding(8, 2, 8, 5)
        })
        val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        row.addView(controlButton("START", Color.rgb(30, 145, 75)) {
            val intent = Intent(this, MainActivity::class.java).apply {
                action = MainActivity.ACTION_START_FROM_OVERLAY
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP or Intent.FLAG_ACTIVITY_SINGLE_TOP)
            }
            startActivity(intent)
        })
        row.addView(controlButton("STOP", Color.rgb(190, 55, 55)) {
            stopService(Intent(this, CaptureService::class.java))
            detecting = false
            refreshControls()
        })
        panel.addView(row)

        val secondRow = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        secondRow.addView(controlButton("EDIT ZONES", Color.rgb(35, 105, 160)) {
            showEditor()
        })
        secondRow.addView(controlButton("DONE", Color.rgb(90, 95, 105)) {
            hideEditor()
        })
        panel.addView(secondRow)

        controls = panel
        controlsParams = WindowManager.LayoutParams(
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,
            PixelFormat.TRANSLUCENT
        ).apply {
            gravity = Gravity.TOP or Gravity.END
            x = 12
            y = 90
        }
        wm.addView(panel, controlsParams)
        refreshControls()
    }

    private fun controlButton(label: String, color: Int, action: () -> Unit): Button =
        Button(this).apply {
            text = label
            textSize = 10f
            setTextColor(Color.WHITE)
            setBackgroundColor(color)
            isAllCaps = true
            minWidth = 0
            minimumWidth = 0
            setPadding(7, 2, 7, 2)
            setOnClickListener { action() }
        }

    private fun refreshControls() {
        controls?.let { panel ->
            val status = panel.getChildAt(0) as? TextView
            status?.text = if (detecting) "DINO BOT • DETECTING" else "DINO BOT • STOPPED"
        }
    }

    private fun showEditor() {
        zoneView?.let {
            it.visibility = View.VISIBLE
            zoneParams.flags = WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN
            wm.updateViewLayout(it, zoneParams)
            it.invalidate()
        }
    }

    private fun hideEditor() {
        zoneView?.let {
            it.visibility = View.GONE
            zoneParams.flags = WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
                WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN or
                WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE
            wm.updateViewLayout(it, zoneParams)
        }
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_EDIT -> showEditor()
            ACTION_LOCK -> hideEditor()
            ACTION_DETECTION_STARTED -> {
                detecting = true
                hideEditor()
            }
            ACTION_DETECTION_STOPPED -> detecting = false
        }
        refreshControls()
        return START_STICKY
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onDestroy() {
        zoneView?.let { if (it.isAttachedToWindow) wm.removeView(it) }
        controls?.let { if (it.isAttachedToWindow) wm.removeView(it) }
        zoneView = null
        controls = null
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
        const val ACTION_DETECTION_STARTED = "DETECTION_STARTED"
        const val ACTION_DETECTION_STOPPED = "DETECTION_STOPPED"
    }
}
