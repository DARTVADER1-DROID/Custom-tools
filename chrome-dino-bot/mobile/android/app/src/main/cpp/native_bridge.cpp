#include <jni.h>
#include <vector>
#include <chrono>
#include <algorithm>
#include <cstdint>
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
    const int left=std::clamp(static_cast<int>(zx),0,static_cast<int>(width));
    const int top=std::clamp(static_cast<int>(zy),0,static_cast<int>(height));
    const int right=std::clamp(static_cast<int>(zx+zw),left,static_cast<int>(width));
    const int bottom=std::clamp(static_cast<int>(zy+zh),top,static_cast<int>(height));
    const int roiWidth=right-left, roiHeight=bottom-top;
    if(roiWidth<3||roiHeight<3) return 0;

    // Copy only the configured detection zone across JNI; avoid converting the full display.
    Frame frame; frame.width=roiWidth; frame.height=roiHeight; frame.stride=roiWidth*3;
    frame.rgb.resize(static_cast<std::size_t>(frame.stride)*static_cast<std::size_t>(roiHeight));
    std::vector<jint> row(static_cast<std::size_t>(roiWidth));
    for(int y=0;y<roiHeight;++y) {
        env->GetIntArrayRegion(pixels,(top+y)*rowStride+left,roiWidth,row.data());
        if(env->ExceptionCheck()) { env->ExceptionClear(); return 0; }
        for(int x=0;x<roiWidth;++x) {
            const auto argb=static_cast<std::uint32_t>(row[static_cast<std::size_t>(x)]);
            const auto i=static_cast<std::size_t>(y*frame.stride+x*3);
            frame.rgb[i]=static_cast<std::uint8_t>((argb>>16)&255);
            frame.rgb[i+1]=static_cast<std::uint8_t>((argb>>8)&255);
            frame.rgb[i+2]=static_cast<std::uint8_t>(argb&255);
        }
    }
    static DetectionConfig config;
    static ObstacleDetector detector(config);
    static ObstacleTracker tracker;
    static DecisionEngine decision(config);
    const auto found=detector.detect(frame,{0,0,roiWidth,roiHeight});
    const auto tracked=tracker.update(found,roiWidth,0.033);
    const auto action=decision.decide(tracked,roiWidth,std::chrono::steady_clock::now());
    return action==Action::Jump?1:(action==Action::Duck?2:0);
}
