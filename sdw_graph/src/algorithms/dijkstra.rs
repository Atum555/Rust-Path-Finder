use priority_queue::PriorityQueue;
use std::cmp::Reverse;

use crate::internals::edge_id::AsEdge;
use crate::internals::node_id::AsNode;
use crate::traits::Weighted;
use crate::{Graph, GraphError, NodeId, Weight, node};

fn relax<N, E, T>(graph: &mut Graph<N, E>, edge: T) -> Result<(), GraphError>
where
    E: Weighted,
    T: for<'g> AsEdge<'g, E>,
{
    let (dst_id, src_id, src_distance, edge_weight) = {
        let edge = edge.as_edge(graph)?;
        let weight = edge.data().weight();
        let src = graph.node(edge.from())?;
        (edge.to(), src.id(), src.distance, weight)
    };

    let dst = graph.node_mut(dst_id)?;

    if dst.distance > src_distance + edge_weight {
        dst.distance = src_distance + edge_weight;
        dst.predecessor = Some(src_id);
    }

    Ok(())
}

fn dijkstra<N, E, T>(graph: &mut Graph<N, E>, mut source: T) -> Result<(), GraphError>
where
    E: Weighted,
    T: for<'g> AsNode<'g, N>,
{
    source.as_node_mut(graph)?.distance = Weight(0.0);

    let mut queue: PriorityQueue<NodeId, Weight> = PriorityQueue::new();

    for (id, node) in graph.nodes() {
        queue.push(*id, 0);
    }

    Ok(())
}
