#include "obstacle_detector.hpp"
#include <algorithm>
#include <cmath>
#include <queue>

namespace bot {
namespace {
int luminance(const std::uint8_t* p) {
    return (299 * static_cast<int>(p[0]) + 587 * static_cast<int>(p[1]) + 114 * static_cast<int>(p[2])) / 1000;
}
}
ObstacleDetector::ObstacleDetector(DetectionConfig config) : config_(config) {}
std::vector<Obstacle> ObstacleDetector::detect(const Frame& frame, const Rect& requested) const {
    std::vector<Obstacle> result;
    if (!frame.valid()) return result;
    const int left = std::clamp(requested.x, 0, frame.width);
    const int top = std::clamp(requested.y, 0, frame.height);
    const int right = std::clamp(requested.x + requested.width, left, frame.width);
    const int bottom = std::clamp(requested.y + requested.height, top, frame.height);
    const int w = right - left, h = bottom - top;
    if (w < 3 || h < 3) return result;

    // Estimate background luminance from a thin border around the detection ROI.
    long long sum = 0; int samples = 0;
    for (int y = top; y < bottom; ++y) for (int x = left; x < right; ++x) {
        if (x != left && x != right - 1 && y != top && y != bottom - 1) continue;
        const auto* p = &frame.rgb[static_cast<std::size_t>(y * frame.stride + x * 3)];
        sum += luminance(p); ++samples;
    }
    if (samples == 0) return result;
    const int background = static_cast<int>(sum / samples);
    std::vector<std::uint8_t> mask(static_cast<std::size_t>(w * h), 0);
    for (int y = 0; y < h; ++y) for (int x = 0; x < w; ++x) {
        const auto* p = &frame.rgb[static_cast<std::size_t>((top + y) * frame.stride + (left + x) * 3)];
        if (std::abs(luminance(p) - background) >= config_.luminance_threshold)
            mask[static_cast<std::size_t>(y * w + x)] = 1;
    }

    std::vector<std::uint8_t> visited(mask.size(), 0);
    const int dx[4] = {1, -1, 0, 0}, dy[4] = {0, 0, 1, -1};
    for (int sy = 0; sy < h; ++sy) for (int sx = 0; sx < w; ++sx) {
        const auto start = static_cast<std::size_t>(sy * w + sx);
        if (!mask[start] || visited[start]) continue;
        std::queue<Point> q; q.push({sx, sy}); visited[start] = 1;
        int minx=sx,maxx=sx,miny=sy,maxy=sy,area=0;
        while (!q.empty()) {
            const Point p=q.front(); q.pop(); ++area;
            minx=std::min(minx,p.x); maxx=std::max(maxx,p.x);
            miny=std::min(miny,p.y); maxy=std::max(maxy,p.y);
            for (int i=0;i<4;++i) {
                const int nx=p.x+dx[i], ny=p.y+dy[i];
                if(nx<0||ny<0||nx>=w||ny>=h) continue;
                const auto idx=static_cast<std::size_t>(ny*w+nx);
                if(mask[idx]&&!visited[idx]) { visited[idx]=1; q.push({nx,ny}); }
            }
        }
        const int cw=maxx-minx+1, ch=maxy-miny+1;
        if(area<config_.min_component_area||area>config_.max_component_area||
           cw<config_.min_width||ch<config_.min_height) continue;
        const int globalY=top+miny+ch/2;
        const int groundLine=top+static_cast<int>(static_cast<double>(h)*config_.ground_line_ratio);
        Obstacle o;
        o.bounds={left+minx,top+miny,cw,ch};
        o.kind=(globalY < groundLine-config_.aerial_margin_px) ? ObstacleKind::Aerial : ObstacleKind::Ground;
        o.confidence=std::min(1.0,static_cast<double>(area)/static_cast<double>(std::max(1,cw*ch)));
        result.push_back(o);
    }
    return result;
}
}
