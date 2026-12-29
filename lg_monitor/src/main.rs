//! Раз в секунду публикует полный список узлов ROS-графа в /lg/nodes.
use std::{thread, time::Duration};

use ros_env::lg_interfaces::msg::{NodeInfo, NodeList};
use rclrs::*;

fn main() -> Result<(), RclrsError> {
    let context = Context::default_from_env()?;
    let executor = context.create_basic_executor();
    let node = executor.create_node("lg_monitor")?;
    let publisher = node.create_publisher::<NodeList>("/lg/nodes")?;

    // Подписок и таймеров пока нет, поэтому spin не нужен.
    loop {
        let mut nodes: Vec<NodeInfo> = node
            .get_node_names()?
            .into_iter()
            // имена с "_" скрытые (служебные узлы CLI)
            .filter(|n| !n.name.starts_with('_'))
            .map(|n| NodeInfo {
                name: n.name,
                ns: n.namespace,
            })
            .collect();
        nodes.sort_by(|a, b| (&a.ns, &a.name).cmp(&(&b.ns, &b.name)));
        println!(
            "узлы: {}",
            nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>().join(", ")
        );
        publisher.publish(NodeList { nodes })?;
        thread::sleep(Duration::from_secs(1));
    }
}
