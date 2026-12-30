cmake_minimum_required(VERSION 3.21)

project(Prism VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

find_package(Qt6 6.5 REQUIRED COMPONENTS
    Core
    Gui
    Qml
    Quick
    QuickControls2
    Multimedia
)

qt_standard_project_setup(REQUIRES 6.5)

set_source_files_properties(
    src/qml/Main.qml PROPERTIES QT_RESOURCE_ALIAS Main.qml
)
set_source_files_properties(
    src/qml/HorizonView.qml PROPERTIES QT_RESOURCE_ALIAS HorizonView.qml
)
set_source_files_properties(
    src/qml/PlayerBar.qml PROPERTIES QT_RESOURCE_ALIAS PlayerBar.qml
)
set_source_files_properties(
    src/qml/LyricsPanel.qml PROPERTIES QT_RESOURCE_ALIAS LyricsPanel.qml
)
set_source_files_properties(
    src/qml/QueuePanel.qml PROPERTIES QT_RESOURCE_ALIAS QueuePanel.qml
)

qt_add_executable(prism
    src/main.cpp
    src/PlayerController.hpp
    src/PlayerController.cpp
)

qt_add_qml_module(prism
    URI Prism
    VERSION 1.0
    QML_FILES
        src/qml/Main.qml
        src/qml/HorizonView.qml
        src/qml/PlayerBar.qml
        src/qml/LyricsPanel.qml
        src/qml/QueuePanel.qml
)

target_link_libraries(prism PRIVATE
    Qt6::Core
    Qt6::Gui
    Qt6::Qml
    Qt6::Quick
    Qt6::QuickControls2
    Qt6::Multimedia
)

install(TARGETS prism
    BUNDLE DESTINATION .
    RUNTIME DESTINATION bin
)
