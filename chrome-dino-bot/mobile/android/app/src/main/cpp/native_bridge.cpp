#include <jni.h>
#include <vector>
#include <chrono>
#include "obstacle_detector.hpp"
#include "obstacle_tracker.hpp"
#include "decision_engine.hpp"
using namespace bot;
extern "C" JNIEXPORT jint JNICALL
Java_dev_dartvader_dinobot_NativeBridge_analyze(JNIEnv* env,jobject,jintArray pixels,
 jint width,jint height,jint rowStride,jint zx,jint zy,jint zw,jint zh) {
    if(!pixels||width<=0||height<=0||rowStride<width) return 0;
    const jsize count=env->GetArrayLength(pixels);
    if(count<rowStride*height) return 0;
    std::vector<jint> src(static_cast<std::size_t>(count));
    env->GetIntArrayRegion(pixels,0,count,src.data());
    if(env->ExceptionCheck()) { env->ExceptionClear(); return 0; }
    Frame frame; frame.width=width; frame.height=height; frame.stride=width*3;
    frame.rgb.resize(static_cast<std::size_t>(frame.stride)*height);
    for(int y=0;y<height;++y) for(int x=0;x<width;++x) {
        const auto argb=static_cast<std::uint32_t>(src[static_cast<std::size_t>(y*rowStride+x)]);
        const auto i=static_cast<std::size_t>(y*frame.stride+x*3);
        frame.rgb[i]=static_cast<std::uint8_t>((argb>>16)&255);
        frame.rgb[i+1]=static_cast<std::uint8_t>((argb>>8)&255);
        frame.rgb[i+2]=static_cast<std::uint8_t>(argb&255);
    }
    static DetectionConfig config;
    static ObstacleDetector detector(config);
    static ObstacleTracker tracker;
    static DecisionEngine decision(config);
    const auto found=detector.detect(frame,{zx,zy,zw,zh});
    std::vector<Obstacle> local=found;
    for(auto& o:local) o.bounds.x-=zx;
    const auto tracked=tracker.update(local,zw,0.033);
    const auto action=decision.decide(tracked,zw,std::chrono::steady_clock::now());
    return action==Action::Jump?1:(action==Action::Duck?2:0);
}
