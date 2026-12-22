package dev.dartvader.dinobot
object NativeBridge {
    init { System.loadLibrary("dino_bot_jni") }
    external fun analyze(argb: IntArray, width: Int, height: Int, rowStridePixels: Int,
                         zoneX: Int, zoneY: Int, zoneWidth: Int, zoneHeight: Int): Int
}
