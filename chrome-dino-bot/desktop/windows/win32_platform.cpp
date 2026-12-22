#include "win32_platform.hpp"
#include <algorithm>
#include <chrono>
#include <thread>
#include <vector>
namespace desktop {
bot::Frame Win32Platform::capture() {
    const int w=GetSystemMetrics(SM_CXSCREEN), h=GetSystemMetrics(SM_CYSCREEN);
    bot::Frame frame; if(w<=0||h<=0) return frame;
    HDC screen=GetDC(nullptr); HDC memory=CreateCompatibleDC(screen);
    HBITMAP bitmap=CreateCompatibleBitmap(screen,w,h);
    HGDIOBJ old=SelectObject(memory,bitmap);
    if(!BitBlt(memory,0,0,w,h,screen,0,0,SRCCOPY|CAPTUREBLT)) {
        SelectObject(memory,old); DeleteObject(bitmap); DeleteDC(memory); ReleaseDC(nullptr,screen); return frame;
    }
    SelectObject(memory,old); // GetDIBits requires the bitmap not to be selected into a DC.
    BITMAPINFO info{}; info.bmiHeader.biSize=sizeof(BITMAPINFOHEADER);
    info.bmiHeader.biWidth=w; info.bmiHeader.biHeight=-h; info.bmiHeader.biPlanes=1;
    info.bmiHeader.biBitCount=32; info.bmiHeader.biCompression=BI_RGB;
    std::vector<std::uint8_t> bgra(static_cast<std::size_t>(w)*static_cast<std::size_t>(h)*4);
    const int rows=GetDIBits(memory,bitmap,0,static_cast<UINT>(h),bgra.data(),&info,DIB_RGB_COLORS);
    DeleteObject(bitmap); DeleteDC(memory); ReleaseDC(nullptr,screen);
    if(rows==0) return frame;
    frame.width=w; frame.height=h; frame.stride=w*3;
    frame.rgb.resize(static_cast<std::size_t>(frame.stride)*static_cast<std::size_t>(h));
    for(int y=0;y<h;++y) for(int x=0;x<w;++x) {
        const auto src=static_cast<std::size_t>((y*w+x)*4), dst=static_cast<std::size_t>(y*frame.stride+x*3);
        frame.rgb[dst]=bgra[src+2]; frame.rgb[dst+1]=bgra[src+1]; frame.rgb[dst+2]=bgra[src];
    }
    return frame;
}
void Win32Platform::perform(bot::Action action,bot::Point output,int hold_ms) {
    if(action==bot::Action::Duck) {
        INPUT down{}; down.type=INPUT_KEYBOARD; down.ki.wVk=VK_DOWN; SendInput(1,&down,sizeof(INPUT));
        std::this_thread::sleep_for(std::chrono::milliseconds(std::max(1,hold_ms)));
        INPUT up{}; up.type=INPUT_KEYBOARD; up.ki.wVk=VK_DOWN; up.ki.dwFlags=KEYEVENTF_KEYUP; SendInput(1,&up,sizeof(INPUT));
        return;
    }
    if(action!=bot::Action::Jump) return;
    SetCursorPos(output.x,output.y);
    INPUT click[2]{};
    click[0].type=INPUT_MOUSE; click[0].mi.dwFlags=MOUSEEVENTF_LEFTDOWN;
    click[1].type=INPUT_MOUSE; click[1].mi.dwFlags=MOUSEEVENTF_LEFTUP;
    SendInput(2,click,sizeof(INPUT));
}
}
