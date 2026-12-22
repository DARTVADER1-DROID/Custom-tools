#include "bot_controller.hpp"
namespace bot {
BotController::BotController(DetectionConfig d,ZoneConfig z,IActionSink& s)
:config_(d),zones_(z),sink_(s),detector_(d),decision_(d){}
Action BotController::process(const Frame& frame,std::chrono::steady_clock::time_point now) {
    if(!frame.valid()) return Action::None;
    auto found=detector_.detect(frame,zones_.detection);
    // The detector returns screen-space boxes; decision logic uses ROI-local coordinates.
    for(auto& obstacle:found) obstacle.bounds.x-=zones_.detection.x;
    double dt=0.0;
    if(previous_frame_.time_since_epoch().count()!=0)
        dt=std::chrono::duration<double>(now-previous_frame_).count();
    previous_frame_=now;
    const auto tracked=tracker_.update(found,zones_.detection.width,dt);
    const Action action=decision_.decide(tracked,zones_.detection.width,now);
    if(action!=Action::None) sink_.perform(action,zones_.output,
        action==Action::Duck?config_.duck_hold_ms:zones_.output_hold_ms);
    return action;
}
void BotController::setZones(ZoneConfig z){zones_=z;reset();}
void BotController::reset(){tracker_.reset();decision_.reset();previous_frame_={};}
}
