#pragma once
#include "bot_types.hpp"
#include "decision_engine.hpp"
#include "obstacle_detector.hpp"
#include "obstacle_tracker.hpp"
#include <chrono>
namespace bot {
class IActionSink {
public:
    virtual ~IActionSink() = default;
    virtual void perform(Action action, Point output, int hold_ms) = 0;
};
class BotController {
public:
    BotController(DetectionConfig detection, ZoneConfig zones, IActionSink& sink);
    Action process(const Frame& frame, std::chrono::steady_clock::time_point now);
    void setZones(ZoneConfig zones);
    void reset();
private:
    DetectionConfig config_;
    ZoneConfig zones_;
    IActionSink& sink_;
    ObstacleDetector detector_;
    ObstacleTracker tracker_;
    DecisionEngine decision_;
    std::chrono::steady_clock::time_point previous_frame_{};
};
}
