use crate::graph::{edge::EdgeId, node::NodeId};

#[derive(Debug)]
pub enum GraphError {
    NodeNotFound(NodeId),
    EdgeNotFound(EdgeId),
    EdgeAlreadyExists {
        from_id: NodeId,
        to_id: NodeId,
        edge_id: EdgeId,
    },
}
