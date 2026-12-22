# Dino Bot — Kotlin Android

A Kotlin-only Android screen autoclicker prototype. No C++, JNI, NDK, CMake, OpenCV or browser inspection.

## Build
Requires JDK 17 and Android SDK 35:
```bash
gradle --no-daemon assembleDebug
```
APK: `app/build/outputs/apk/debug/app-debug.apk`

## GitHub Actions
The `Dino Bot Android APK` workflow builds the debug APK and publishes it as the `dino-bot-debug-apk` artifact. Download it from the successful workflow run's Artifacts section.

## Use
1. Install and open Dino Bot.
2. Grant display-over-other-apps permission.
3. Enable Dino Bot under Android Accessibility settings.
4. Open the Dino game in another app/browser.
5. Return to Dino Bot, choose **Edit zones**, and position:
   - Green rectangle: obstacle detection area (drag inside to move; drag bottom-right handle to resize).
   - Cyan dot: touch/click output position.
   - Yellow vertical marker: Dino collision X reference; drag horizontally to align with the Dino.
6. Start the bot and approve Android screen capture.
7. To stop, return to Dino Bot and press **Stop bot**.

## Timing model
The vision engine samples the configured rectangle, extracts high-contrast connected components, tracks the nearest obstacle's horizontal position across frames, estimates pixels/second, and calculates time-to-contact against the independent yellow collision marker. It selects jump or duck using the obstacle's vertical location and configurable timing thresholds in `ObstacleEngine.kt`.

## Limitations
This is a lightweight heuristic detector, not a trained YOLO model. It is best suited to high-contrast side-scrolling games. Animated backgrounds, night mode, scaling, overlapping objects and non-Dino obstacle designs may need detector tuning. Test with the game visible and calibrate the collision marker. Android may restrict AccessibilityService gestures in some apps. MediaProjection capture requires explicit approval each session.
