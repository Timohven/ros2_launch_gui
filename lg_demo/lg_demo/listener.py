import rclpy
from rclpy.node import Node
from std_msgs.msg import String


class Listener(Node):
    def __init__(self):
        super().__init__('listener')
        self.subscription = self.create_subscription(
            String, 'chatter', self.listener_callback, 10)

    def listener_callback(self, msg):
        self.get_logger().info(msg.data)


def main():
    rclpy.init()
    try:
        rclpy.spin(Listener())
    except KeyboardInterrupt:
        pass
