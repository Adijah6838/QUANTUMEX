cmake_minimum_required(VERSION 3.15)
project(quantumex_market_engine)

set(CMAKE_CXX_STANDARD 17)

include(FetchContent)

FetchContent_Declare(json URL https://github.com/nlohmann/json/releases/download/v3.11.3/json.tar.xz)
FetchContent_MakeAvailable(json)

FetchContent_Declare(httplib URL https://github.com/yhirose/cpp-httplib/archive/refs/tags/v0.15.3.zip)
FetchContent_MakeAvailable(httplib)

include_directories(include)
include_directories(${httplib_SOURCE_DIR})

add_executable(market_engine 
    src/main.cpp 
    src/market_data.cpp
)

target_link_libraries(market_engine PRIVATE nlohmann_json::nlohmann_json ws2_32)
