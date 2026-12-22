#pragma once
#include "bot_types.hpp"
#include <vector>
namespace bot {
class ObstacleDetector {
public:
    explicit ObstacleDetector(DetectionConfig config = {});
    std::vector<Obstacle> detect(const Frame& frame, const Rect& roi) const;
private:
    DetectionConfig config_;
};
}
