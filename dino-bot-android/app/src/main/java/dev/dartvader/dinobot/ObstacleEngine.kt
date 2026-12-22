package dev.dartvader.dinobot

import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min

/**
 * Dependency-free screen vision. All coordinates are in captured-display pixels.
 * A detection zone is only the search area; collisionX is the independent Dino
 * collision reference used to calculate time-to-contact.
 */
internal class ObstacleEngine {
    data class Box(val x: Int, val y: Int, val width: Int, val height: Int, val area: Int)
    enum class Action { NONE, JUMP, DUCK }
    data class Result(val action: Action, val ttcSeconds: Double?, val obstacle: Box?, val confidence: Double)

    private var previousX: Double? = null
    private var previousAtMs: Long = 0L
    private var lastActionAtMs: Long = 0L
    private var lastObstacleKey: Int? = null

    @Synchronized
    fun analyze(
        pixels: IntArray,
        rowPixels: Int,
        screenWidth: Int,
        screenHeight: Int,
        zoneX: Int,
        zoneY: Int,
        zoneWidth: Int,
        zoneHeight: Int,
        collisionX: Int,
        nowMs: Long
    ): Result {
        if (rowPixels <= 0 || screenWidth <= 0 || screenHeight <= 0 ||
            pixels.size < rowPixels * screenHeight) return Result(Action.NONE, null, null, 0.0)

        val left = zoneX.coerceIn(0, screenWidth - 1)
        val top = zoneY.coerceIn(0, screenHeight - 1)
        val right = (zoneX + zoneWidth).coerceIn(left + 1, screenWidth)
        val bottom = (zoneY + zoneHeight).coerceIn(top + 1, screenHeight)
        val w = right - left
        val h = bottom - top
        if (w < 8 || h < 8) return Result(Action.NONE, null, null, 0.0)

        fun lum(argb: Int): Int {
            val r = (argb shr 16) and 255
            val g = (argb shr 8) and 255
            val b = argb and 255
            return (299 * r + 587 * g + 114 * b) / 1000
        }

        var borderSum = 0L
        var borderCount = 0
        val sampleStep = max(1, min(w, h) / 80)
        var yy = 0
        while (yy < h) {
            var xx = 0
            while (xx < w) {
                if (xx == 0 || yy == 0 || xx >= w - sampleStep || yy >= h - sampleStep) {
                    borderSum += lum(pixels[(top + yy) * rowPixels + left + xx])
                    borderCount++
                }
                xx += sampleStep
            }
            yy += sampleStep
        }
        if (borderCount == 0) return Result(Action.NONE, null, null, 0.0)
        val background = (borderSum / borderCount).toInt()
        val mask = BooleanArray(w * h)
        for (y in 0 until h) for (x in 0 until w) {
            val value = lum(pixels[(top + y) * rowPixels + left + x])
            mask[y * w + x] = abs(value - background) >= 38
        }

        val seen = BooleanArray(mask.size)
        val queue = IntArray(mask.size)
        var best: Box? = null
        var bestScore = 0
        for (sy in 0 until h) for (sx in 0 until w) {
            val start = sy * w + sx
            if (!mask[start] || seen[start]) continue
            var head = 0
            var tail = 0
            queue[tail++] = start
            seen[start] = true
            var minX = sx; var maxX = sx; var minY = sy; var maxY = sy; var area = 0
            while (head < tail) {
                val index = queue[head++]
                val x = index % w
                val y = index / w
                area++
                minX = min(minX, x); maxX = max(maxX, x)
                minY = min(minY, y); maxY = max(maxY, y)
                val neighbors = intArrayOf(index - 1, index + 1, index - w, index + w)
                for (n in neighbors) {
                    if (n < 0 || n >= mask.size) continue
                    val nx = n % w
                    if (abs(nx - x) > 1 || !mask[n] || seen[n]) continue
                    seen[n] = true
                    queue[tail++] = n
                }
            }
            val bw = maxX - minX + 1
            val bh = maxY - minY + 1
            if (area < 10 || area > w * h / 3 || bw < 3 || bh < 4) continue
            val score = area + bw * bh / 8
            if (score > bestScore) {
                bestScore = score
                best = Box(left + minX, top + minY, bw, bh, area)
            }
        }

        val obstacle = best
        if (obstacle == null) {
            if (previousX != null && nowMs - previousAtMs > 500) previousX = null
            return Result(Action.NONE, null, null, 0.0)
        }

        val centerX = obstacle.x + obstacle.width / 2.0
        val elapsed = ((nowMs - previousAtMs).coerceAtLeast(1L)) / 1000.0
        val speed = if (previousX != null && nowMs > previousAtMs) {
            ((previousX!! - centerX) / elapsed).coerceAtLeast(0.0)
        } else 0.0
        previousX = centerX
        previousAtMs = nowMs

        // Require an approaching object and predict its leading edge reaching Dino.
        if (speed < 25.0) return Result(Action.NONE, null, obstacle, 0.35)
        val distance = (obstacle.x - collisionX).toDouble()
        val ttc = (distance / speed).coerceAtLeast(0.0)
        val groundLine = top + (h * 0.78).toInt()
        val isAerial = obstacle.y + obstacle.height / 2 < groundLine - h * 0.12
        val action = when {
            ttc > 0.85 -> Action.NONE
            isAerial && ttc <= 0.55 -> Action.DUCK
            !isAerial && ttc <= 0.68 -> Action.JUMP
            else -> Action.NONE
        }
        val key = obstacle.x / 18
        val cooldown = if (action == Action.DUCK) 260L else 480L
        val isNewObstacle = lastObstacleKey == null || abs(key - lastObstacleKey!!) > 2
        if (action != Action.NONE && nowMs - lastActionAtMs >= cooldown && (isNewObstacle || nowMs - lastActionAtMs > 700)) {
            lastActionAtMs = nowMs
            lastObstacleKey = key
            return Result(action, ttc, obstacle, 0.78)
        }
        return Result(Action.NONE, ttc, obstacle, 0.65)
    }

    @Synchronized
    fun reset() {
        previousX = null
        previousAtMs = 0L
        lastActionAtMs = 0L
        lastObstacleKey = null
    }
}
