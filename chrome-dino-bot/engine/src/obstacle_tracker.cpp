#include "obstacle_tracker.hpp"
#include <algorithm>
#include <cstdlib>
namespace bot {
std::vector<Obstacle> ObstacleTracker::update(const std::vector<Obstacle>& current, int, double elapsed) {
    auto tracked=current;
    if(elapsed>0.001 && elapsed<1.0) {
        for(auto& item:tracked) {
            const Obstacle* nearest=nullptr; int best=1000000;
            for(const auto& old:previous_) {
                const int d=std::abs(item.bounds.x-old.bounds.x)+std::abs(item.bounds.y-old.bounds.y);
                if(d<best) {best=d; nearest=&old;}
            }
            if(nearest && best<90) item.velocity_x=static_cast<double>(item.bounds.x-nearest->bounds.x)/elapsed;
        }
    }
    previous_=tracked;
    return tracked;
}
void ObstacleTracker::reset(){previous_.clear();}
}
