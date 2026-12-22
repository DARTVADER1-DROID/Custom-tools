#pragma once
#include <cstdint>
#include <vector>

namespace bot {
struct Point { int x{0}; int y{0}; };
struct Rect { int x{0}; int y{0}; int width{0}; int height{0}; };
struct Frame {
    int width{0};
    int height{0};
    int stride{0};
    std::vector<std::uint8_t> rgb;
    bool valid() const noexcept {
        return width > 0 && height > 0 && stride >= width * 3 &&
               rgb.size() >= static_cast<std::size_t>(stride) * static_cast<std::size_t>(height);
    }
};
enum class ObstacleKind { Ground, Aerial };
struct Obstacle {
    Rect bounds;
    ObstacleKind kind{ObstacleKind::Ground};
    double confidence{0.0};
    double velocity_x{0.0};
};
enum class Action { None, Jump, Duck };
struct DetectionConfig {
    int luminance_threshold{42};
    int min_component_area{5};
    int max_component_area{12000};
    int min_width{2};
    int min_height{3};
    double ground_line_ratio{0.78};
    int aerial_margin_px{28};
    int reaction_distance_px{115};
    int jump_cooldown_ms{420};
    int duck_hold_ms{180};
};
struct ZoneConfig { Rect detection; Point output; int output_hold_ms{65}; };
}
