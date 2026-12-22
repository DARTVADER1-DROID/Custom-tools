# Intelligent Screen Autoclicker

A lightweight, game-agnostic screen automation prototype. Configure a **detection zone** and an **output point**; the shared C++ engine detects moving obstacles and chooses an action. Chrome Dino is the first profile, not a hard-coded integration.

## Architecture
- `engine/`: dependency-free C++17 frame processing, connected-component detection, tracking, collision prediction and action selection.
- `desktop/windows/`: Windows screen capture and input adapter (Win32 GDI + SendInput).
- `mobile/android/`: Android overlay/configuration shell, MediaProjection capture and AccessibilityService gesture output.
- No OpenCV, browser debugging protocol, game DOM, or game JavaScript access.

## Current implementation status
The shared engine and its deterministic tests are implemented. Platform projects are integration scaffolds: Android requires a user-approved MediaProjection session and an enabled accessibility service; Windows requires a desktop build. Do not assume the platform shells have been compiled on this runner.

## Engine build (Windows, Linux, macOS)
```sh
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build --config Release
ctest --test-dir build --output-on-failure
```

## Detection model
The detector estimates the background from the ROI border, thresholds foreground pixels by luminance difference, then extracts connected components. It rejects tiny/noisy components and classifies components above the configured ground line as aerial obstacles (bird profile) and those near the ground line as ground obstacles. Temporal tracking estimates horizontal speed. The decision engine uses time-to-contact, configurable reaction distance and cooldown.

This is a deliberately dependency-free baseline, not a trained object detector. It works best with high-contrast games and a tightly framed detection zone. Night mode, animated backgrounds, scaling and overlapping sprites may require tuning.

## Safety / permissions
Android cannot silently capture another app or inject arbitrary touches. The user must explicitly approve screen capture and enable the app's AccessibilityService. The overlay permission is separately required to draw zones over other apps. Android gesture injection is subject to OS policy and app compatibility.

## Configuration
Coordinates are normalized to the captured screen (0.0–1.0). The detection rectangle is `x,y,width,height`; output is a normalized tap point. The platform UI should persist these values and pass pixel-space crops/points to the engine.

## Roadmap
1. Tune thresholds and temporal tracking against real Dino screenshots.
2. Add visual zone handles and settings persistence to the Android shell.
3. Finish and validate the native Windows overlay/configuration UI.
4. Add replay fixtures and confidence/debug visualization.
