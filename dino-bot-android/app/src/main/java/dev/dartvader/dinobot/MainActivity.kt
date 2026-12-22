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
            text = "Configure the green detection rectangle, cyan output point and yellow Dino collision marker over your game. The bot estimates obstacle speed and time-to-collision from successive frames."
            setPadding(0, 12, 0, 18)
        })
        addButton(root, "1. Grant display overlay permission") {
            startActivity(Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:$packageName")))
        }
        addButton(root, "2. Enable Dino Bot accessibility service") {
            startActivity(Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS))
        }
        addButton(root, "3. Edit zones on screen") {
            if (Settings.canDrawOverlays(this)) {
                startService(Intent(this, OverlayService::class.java).setAction(OverlayService.ACTION_EDIT))
            } else {
                startActivity(Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:$packageName")))
            }
        }
        addButton(root, "4. Start bot (screen capture permission)") {
            if (!Settings.canDrawOverlays(this)) {
                startActivity(Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:$packageName")))
                return@addButton
            }
            startService(Intent(this, OverlayService::class.java).setAction(OverlayService.ACTION_LOCK))
            val manager = getSystemService(MEDIA_PROJECTION_SERVICE) as MediaProjectionManager
            startActivityForResult(manager.createScreenCaptureIntent(), captureRequest)
        }
        addButton(root, "Stop bot / unlock zones") {
            stopService(Intent(this, CaptureService::class.java))
            startService(Intent(this, OverlayService::class.java).setAction(OverlayService.ACTION_EDIT))
        }
        root.addView(TextView(this).apply {
            textSize = 12f
            text = "Permissions are user-controlled. Android requires explicit screen-capture approval and an enabled AccessibilityService for gestures. Detection is heuristic and should be calibrated against the game before unattended use."
            setPadding(0, 20, 0, 0)
        })
        setContentView(root)
    }

    private fun addButton(root: LinearLayout, label: String, action: () -> Unit) {
        root.addView(Button(this).apply { text = label; setOnClickListener { action() } })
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
        } else {
            startService(Intent(this, OverlayService::class.java).setAction(OverlayService.ACTION_EDIT))
        }
    }
}
