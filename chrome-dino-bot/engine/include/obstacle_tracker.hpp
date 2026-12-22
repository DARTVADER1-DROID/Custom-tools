#pragma once
#include "bot_types.hpp"
#include <vector>
namespace bot {
class ObstacleTracker {
public:
    std::vector<Obstacle> update(const std::vector<Obstacle>& current, int frame_width, double elapsed_seconds);
    void reset();
private:
    std::vector<Obstacle> previous_;
};
}
