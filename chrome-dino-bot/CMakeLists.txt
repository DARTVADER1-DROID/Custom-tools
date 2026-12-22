cmake_minimum_required(VERSION 3.20)
project(IntelligentAutoclicker VERSION 0.1.0 LANGUAGES CXX)
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

set(ENGINE_SOURCES
    engine/src/obstacle_detector.cpp
    engine/src/obstacle_tracker.cpp
    engine/src/decision_engine.cpp
    engine/src/bot_controller.cpp)
add_library(bot_engine STATIC ${ENGINE_SOURCES})
target_include_directories(bot_engine PUBLIC engine/include)
if(MSVC)
  target_compile_options(bot_engine PRIVATE /W4 /permissive-)
else()
  target_compile_options(bot_engine PRIVATE -Wall -Wextra -Wpedantic -Wconversion)
endif()

add_executable(engine_tests tests/engine_tests.cpp)
target_link_libraries(engine_tests PRIVATE bot_engine)
enable_testing()
add_test(NAME engine_tests COMMAND engine_tests)

if(WIN32)
  add_executable(dino_bot_windows desktop/windows/main.cpp desktop/windows/win32_platform.cpp)
  target_link_libraries(dino_bot_windows PRIVATE bot_engine user32 gdi32)
  target_include_directories(dino_bot_windows PRIVATE desktop/windows)
endif()

if(ANDROID)
  add_library(dino_bot_jni SHARED mobile/android/app/src/main/cpp/native_bridge.cpp)
  target_link_libraries(dino_bot_jni PRIVATE bot_engine android log)
endif()
