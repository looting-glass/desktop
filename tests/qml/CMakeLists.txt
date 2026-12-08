# The QML tests' runner: Qt Quick Test with the app's image providers registered, which
# qmltestrunner has no way to do. See docs/development.md for how to build and run it.
cmake_minimum_required(VERSION 3.21)
project(lootingglass_qml_tests LANGUAGES CXX)

find_package(Qt6 REQUIRED COMPONENTS Network Quick QuickTest)
qt_standard_project_setup()

set(APP_DIR "${CMAKE_CURRENT_SOURCE_DIR}/../..")
qt_add_executable(qmltests
    main.cpp
    "${APP_DIR}/cpp/bundled_svgs.cpp"
    "${APP_DIR}/cpp/item_icons.cpp"
)
target_include_directories(qmltests PRIVATE "${APP_DIR}/cpp")
target_compile_definitions(qmltests PRIVATE
    QUICK_TEST_SOURCE_DIR="${CMAKE_CURRENT_SOURCE_DIR}"
    LOOTINGGLASS_SOURCE_DIR="${APP_DIR}"
)
target_link_libraries(qmltests PRIVATE Qt6::Network Qt6::Quick Qt6::QuickTest)
