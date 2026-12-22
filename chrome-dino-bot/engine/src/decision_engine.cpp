#include "decision_engine.hpp"
#include <algorithm>
#include <limits>
namespace bot {
DecisionEngine::DecisionEngine(DetectionConfig config):config_(config){}
Action DecisionEngine::decide(const std::vector<Obstacle>& obstacles,int roiWidth,
                              std::chrono::steady_clock::time_point now) {
    if(obstacles.empty()) return Action::None;
    const Obstacle* nearest=nullptr;
    int nearestX=std::numeric_limits<int>::max();
    for(const auto& o:obstacles) if(o.bounds.x<nearestX) {nearest=&o;nearestX=o.bounds.x;}
    if(!nearest) return Action::None;
    const int distance=nearest->bounds.x;
    if(distance>config_.reaction_distance_px) return Action::None;
    if(nearest->kind==ObstacleKind::Aerial) return Action::Duck;
    if(has_jumped_) {
        const auto elapsed=std::chrono::duration_cast<std::chrono::milliseconds>(now-last_jump_).count();
        if(elapsed<config_.jump_cooldown_ms) return Action::None;
    }
    // Avoid repeated jumps when the same obstacle remains in the ROI.
    if(distance < std::max(8, roiWidth/18)) return Action::None;
    last_jump_=now; has_jumped_=true;
    return Action::Jump;
}
void DecisionEngine::reset(){has_jumped_=false;last_jump_={};}
}
