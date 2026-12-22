package dev.dartvader.dinobot

import android.accessibilityservice.AccessibilityService
import android.accessibilityservice.GestureDescription
import android.graphics.Path
import android.view.accessibility.AccessibilityEvent

class BotAccessibilityService : AccessibilityService() {
    override fun onAccessibilityEvent(event: AccessibilityEvent?) = Unit
    override fun onInterrupt() = Unit

    override fun onServiceConnected() {
        active = this
    }

    override fun onDestroy() {
        if (active === this) active = null
        super.onDestroy()
    }

    fun performBotAction(action: ObstacleEngine.Action, x: Float, y: Float, holdMs: Long) {
        if (action == ObstacleEngine.Action.NONE) return
        val path = Path().apply {
            moveTo(x, y)
            if (action == ObstacleEngine.Action.DUCK) lineTo(x, y + 1f)
        }
        val duration = if (action == ObstacleEngine.Action.DUCK) holdMs.coerceIn(120L, 500L) else 65L
        val gesture = GestureDescription.Builder()
            .addStroke(GestureDescription.StrokeDescription(path, 0L, duration))
            .build()
        dispatchGesture(gesture, null, null)
    }

    companion object {
        @Volatile private var active: BotAccessibilityService? = null
        fun send(action: ObstacleEngine.Action, x: Float, y: Float, holdMs: Long) {
            active?.performBotAction(action, x, y, holdMs)
        }
    }
}
