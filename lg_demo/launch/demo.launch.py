from launch import LaunchDescription
from launch_ros.actions import Node


def generate_launch_description():
    return LaunchDescription([
        Node(package='lg_demo', executable='talker'),
        Node(package='lg_demo', executable='listener', output='screen'),
    ])
