


use crate::graph::{EdgeId, Graph, GraphError};

use super::weight::HasDistance;

fn relax<N, E>(graph: &mut Graph<N, E>, edge_id: EdgeId) -> Result<(), GraphError>
where
    E: HasDistance,
{
    let edge = match graph.edge(edge_id) {
        Some(edge) => edge,
        None => GraphError::EdgeNotFound(edge_id)?,
    };

    let edge_distance = edge.data().distance();
    let dest_node = graph.node(edge.)
}
