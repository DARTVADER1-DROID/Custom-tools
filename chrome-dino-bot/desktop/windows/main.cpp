#include "win32_platform.hpp"
#include <chrono>
#include <iostream>
#include <thread>
int main() {
    using namespace std::chrono_literals;
    int x=0,y=0,w=0,h=0,ox=0,oy=0;
    std::cout<<"Detection zone (x y width height), in screen pixels: ";
    if(!(std::cin>>x>>y>>w>>h)||w<=0||h<=0) { std::cerr<<"Invalid detection zone.\n"; return 2; }
    std::cout<<"Output click point (x y), in screen pixels: ";
    if(!(std::cin>>ox>>oy)) { std::cerr<<"Invalid output point.\n"; return 2; }
    desktop::Win32Platform platform;
    bot::DetectionConfig detection;
    bot::ZoneConfig zones{{x,y,w,h},{ox,oy},65};
    bot::BotController controller(detection,zones,platform);
    std::cout<<"Running. Focus the game window; press Ctrl+C to stop.\n";
    while(true) {
        const auto frame=platform.capture();
        controller.process(frame,std::chrono::steady_clock::now());
        std::this_thread::sleep_for(16ms);
    }
}
