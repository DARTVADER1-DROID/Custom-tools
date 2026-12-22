#pragma once
#include "bot_types.hpp"
#include <chrono>
namespace bot {
class DecisionEngine {
public:
    explicit DecisionEngine(DetectionConfig config = {});
    Action decide(const std::vector<Obstacle>& obstacles, int roi_width,
                  std::chrono::steady_clock::time_point now);
    void reset();
private:
    DetectionConfig config_;
    std::chrono::steady_clock::time_point last_jump_{};
    bool has_jumped_{false};
};
}
