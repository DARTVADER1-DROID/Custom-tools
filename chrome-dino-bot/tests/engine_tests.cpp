#include "obstacle_detector.hpp"
#include "decision_engine.hpp"
#include <cassert>
#include <chrono>
#include <iostream>
int main() {
    using namespace bot;
    Frame f; f.width=100; f.height=60; f.stride=300; f.rgb.assign(18000,255);
    // Draw a dark cactus-like block inside the ROI.
    for(int y=35;y<55;++y) for(int x=70;x<77;++x) {
        auto i=static_cast<std::size_t>(y*f.stride+x*3);
        f.rgb[i]=f.rgb[i+1]=f.rgb[i+2]=20;
    }
    ObstacleDetector detector;
    auto found=detector.detect(f,{0,0,100,60});
    assert(!found.empty());
    assert(found.front().kind==ObstacleKind::Ground);
    DetectionConfig cfg; cfg.reaction_distance_px=120;
    DecisionEngine decision(cfg);
    const auto now=std::chrono::steady_clock::now();
    assert(decision.decide(found,100,now)==Action::Jump);
    assert(decision.decide(found,100,now+std::chrono::milliseconds(50))==Action::None);
    std::cout << "engine tests passed\n";
}
