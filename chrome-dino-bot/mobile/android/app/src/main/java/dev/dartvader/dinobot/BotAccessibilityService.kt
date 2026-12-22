package dev.dartvader.dinobot

import android.accessibilityservice.AccessibilityService
import android.accessibilityservice.GestureDescription
import android.graphics.Path
import android.graphics.Point
import android.view.accessibility.AccessibilityEvent

class BotAccessibilityService : AccessibilityService() {
    override fun onAccessibilityEvent(event: AccessibilityEvent?) {}
    override fun onInterrupt() {}
    override fun onServiceConnected() { instance = this }
    override fun onDestroy() { if (instance === this) instance = null; super.onDestroy() }
    fun issue(action: Int, x: Float, y: Float) {
        if (action == 0) return
        val path = Path().apply {
            moveTo(x, y)
            if (action == 2) lineTo(x, y + 90f)
        }
        val duration = if (action == 2) 190L else 55L
        val stroke = GestureDescription.StrokeDescription(path, 0, duration)
        dispatchGesture(GestureDescription.Builder().addStroke(stroke).build(), null, null)
    }
    companion object {
        @Volatile private var instance: BotAccessibilityService? = null
        fun send(action: Int, x: Float, y: Float) { instance?.issue(action, x, y) }
    }
}
