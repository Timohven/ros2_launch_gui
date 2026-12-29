# ROS 2 Launch GUI

A learning project. Ubuntu 24.04, ROS 2 Jazzy.

## Installation
    cd ~/ros2_ws/src
    git clone git@github.com:timohven/ros2_launch_gui.git
    vcs import . < ros2_launch_gui/deps.repos

## Build
    cd ~/ros2_ws
    source /opt/ros/jazzy/setup.bash
    colcon build --packages-up-to rosidl_generator_rs
    source install/setup.bash
    colcon build --packages-up-to lg_interfaces rcl_interfaces rosgraph_msgs lg_demo
    source install/setup.bash
    colcon build --packages-up-to lg_monitor

Requires Rust, cargo-ament-build, colcon-cargo and colcon-ros-cargo.
