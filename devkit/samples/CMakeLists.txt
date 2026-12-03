# The kit's samples: cmake -S devkit/samples -B build-samples && cmake --build build-samples
cmake_minimum_required(VERSION 3.13)
project(AztekDevkitSamples LANGUAGES CXX)
if(NOT CMAKE_BUILD_TYPE AND NOT CMAKE_CONFIGURATION_TYPES)
  set(CMAKE_BUILD_TYPE Release)
endif()

find_package(AztekDevkit REQUIRED CONFIG PATHS "${CMAKE_CURRENT_SOURCE_DIR}/../cmake" NO_DEFAULT_PATH)

include(CTest)

aztek_add_plugin(helloCmd SOURCES helloCmd/helloCmd.cpp)
aztek_add_plugin(scaleNode SOURCES scaleNode/scaleNode.cpp)
aztek_add_plugin(rippleDeformer SOURCES rippleDeformer/rippleDeformer.cpp)

if(BUILD_TESTING)
  add_executable(nurbscurvedata_test ../tests/nurbscurvedata.cpp)
  target_link_libraries(nurbscurvedata_test PRIVATE AztekDevkit::api)
  add_test(NAME nurbscurvedata COMMAND nurbscurvedata_test)
  add_executable(mstringarray ../tests/mstringarray.cpp)
  target_link_libraries(mstringarray PRIVATE AztekDevkit::api)
  add_test(NAME mstringarray COMMAND mstringarray)
  add_executable(margparser_m ../tests/margparser_m.cpp)
  target_link_libraries(margparser_m PRIVATE AztekDevkit::api)
  add_test(NAME margparser_m COMMAND margparser_m)
  add_executable(uuid_string ../tests/uuid_string.cpp)
  target_link_libraries(uuid_string PRIVATE AztekDevkit::api)
  add_test(NAME uuid_string COMMAND uuid_string)
endif()
