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
    private val captureRequest = 41
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val layout = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(28, 36, 28, 24) }
        layout.addView(TextView(this).apply {
            text = "Intelligent Dino Autoclicker\n\n1. Grant overlay permission.\n2. Enable Dino Bot Accessibility Service.\n3. Edit the detection zone and output point.\n4. Start capture; the overlay becomes click-through."
            textSize = 16f
        })
        fun button(label: String, action: () -> Unit) {
            layout.addView(Button(this).apply { text = label; setOnClickListener { action() } })
        }
        button("Grant overlay permission") {
            startActivity(Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:$packageName")))
        }
        button("Enable accessibility service") { startActivity(Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS)) }
        button("Edit zones") {
            if (Settings.canDrawOverlays(this)) startService(Intent(this, OverlayService::class.java).setAction("EDIT"))
            else startActivity(Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:$packageName")))
        }
        button("Start screen capture") {
            startService(Intent(this, OverlayService::class.java).setAction("LOCK"))
            val manager = getSystemService(MEDIA_PROJECTION_SERVICE) as MediaProjectionManager
            startActivityForResult(manager.createScreenCaptureIntent(), captureRequest)
        }
        button("Stop bot / unlock overlay") {
            stopService(Intent(this, CaptureService::class.java))
            startService(Intent(this, OverlayService::class.java).setAction("EDIT"))
        }
        setContentView(layout)
    }
    @Deprecated("Activity result API retained for compatibility with MediaProjection grant flow")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode == captureRequest && resultCode == RESULT_OK && data != null) {
            val intent = Intent(this, CaptureService::class.java).apply {
                putExtra("resultCode", resultCode); putExtra("projectionData", data)
            }
            startForegroundService(intent)
        }
    }
}
