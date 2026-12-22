#pragma once
#include "bot_controller.hpp"
#include <windows.h>
namespace desktop {
class Win32Platform final : public bot::IActionSink {
public:
    bot::Frame capture();
    void perform(bot::Action action, bot::Point output, int hold_ms) override;
};
}
