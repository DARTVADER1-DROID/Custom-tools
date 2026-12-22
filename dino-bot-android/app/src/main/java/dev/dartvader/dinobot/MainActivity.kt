package dev.dartvader.dinobot

import android.app.Activity
import android.content.Intent
import android.media.projection.MediaProjectionManager
import android.net.Uri
import android.os.Bundle
import android.provider.Settings
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView

class MainActivity : Activity() {
    private val captureRequest = 701

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        buildScreen()
        if (Settings.canDrawOverlays(this)) {
            startService(Intent(this, OverlayService::class.java).setAction(OverlayService.ACTION_LOCK))
        }
        if (intent?.action == ACTION_START_FROM_OVERLAY) requestCapture()
    }

    private fun buildScreen() {
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(28, 32, 28, 24)
        }
        root.addView(TextView(this).apply {
            textSize = 21f
            text = "Dino Bot — Screen Autoplayer"
        })
        root.addView(TextView(this).apply {
            textSize = 14f
            text = "Use the floating controller while playing. START requests Android screen-capture permission; STOP immediately ends detection. EDIT ZONES opens the transparent calibration layer and DONE closes it so the game remains touchable."
            setPadding(0, 12, 0, 18)
        })
        addButton(root, "1. Grant display overlay permission") {
            startActivity(Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:$packageName")))
        }
        addButton(root, "2. Enable Dino Bot accessibility service") {
            startActivity(Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS))
        }
        addButton(root, "3. Show floating controller / edit zones") {
            if (Settings.canDrawOverlays(this)) {
                startService(Intent(this, OverlayService::class.java).setAction(OverlayService.ACTION_EDIT))
            } else {
                startActivity(Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:$packageName")))
            }
        }
        addButton(root, "4. Start detection") { requestCapture() }
        addButton(root, "Stop detection") {
            stopService(Intent(this, CaptureService::class.java))
            if (Settings.canDrawOverlays(this)) {
                startService(Intent(this, OverlayService::class.java).setAction(OverlayService.ACTION_DETECTION_STOPPED))
            }
        }
        root.addView(TextView(this).apply {
            textSize = 12f
            text = "Recovery: the floating STOP button and the persistent Dino Bot notification both stop screen analysis. Use DONE on the floating controller to close the full-screen calibration layer. The small controller stays available over other apps."
            setPadding(0, 20, 0, 0)
        })
        setContentView(root)
    }

    private fun requestCapture() {
        if (!Settings.canDrawOverlays(this)) {
            startActivity(Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:$packageName")))
            return
        }
        startService(Intent(this, OverlayService::class.java).setAction(OverlayService.ACTION_LOCK))
        val manager = getSystemService(MEDIA_PROJECTION_SERVICE) as MediaProjectionManager
        startActivityForResult(manager.createScreenCaptureIntent(), captureRequest)
    }

    private fun addButton(root: LinearLayout, label: String, action: () -> Unit) {
        root.addView(Button(this).apply { text = label; setOnClickListener { action() } })
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        if (intent.action == ACTION_START_FROM_OVERLAY) requestCapture()
    }

    @Deprecated("Activity result API retained for compatibility with MediaProjection grant flow")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode == captureRequest && resultCode == RESULT_OK && data != null) {
            val service = Intent(this, CaptureService::class.java).apply {
                putExtra(CaptureService.EXTRA_RESULT_CODE, resultCode)
                putExtra(CaptureService.EXTRA_PROJECTION_DATA, data)
            }
            startForegroundService(service)
            startService(Intent(this, OverlayService::class.java).setAction(OverlayService.ACTION_DETECTION_STARTED))
        } else if (requestCode == captureRequest) {
            startService(Intent(this, OverlayService::class.java).setAction(OverlayService.ACTION_DETECTION_STOPPED))
        }
    }

    companion object {
        const val ACTION_START_FROM_OVERLAY = "dev.dartvader.dinobot.START_FROM_OVERLAY"
    }
}
