cmake_minimum_required(VERSION 3.16)
project(netless_native LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

add_library(netless_native STATIC src/fragment.cpp)
target_include_directories(netless_native PUBLIC include)
target_compile_options(netless_native PRIVATE -Wall -Wextra -Werror)

option(NETLESS_BUILD_TESTS "Build native self-tests" ON)
if(NETLESS_BUILD_TESTS)
  add_executable(netless_native_test tests/self_test.cpp)
  target_link_libraries(netless_native_test PRIVATE netless_native)
  enable_testing()
  add_test(NAME netless_native_test COMMAND netless_native_test)
endif()
