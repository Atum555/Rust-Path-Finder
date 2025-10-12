use std::collections::HashMap;

use crate::graph::edge::EdgeId;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct NodeId(u64);

#[derive(Debug)]
pub struct Node<NodeData, AlgoNodeData> {
    id: NodeId,
    pub incoming: HashMap<NodeId, EdgeId>,
    pub outgoing: HashMap<NodeId, EdgeId>,

    data: NodeData,
    algorithm_data: AlgoNodeData,
}

impl NodeId {
    pub(super) fn increment(&mut self) {
        self.0 += 1;
    }
}

impl std::fmt::Debug for NodeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // always print inline, even if f.alternate() is true
        write!(f, "NodeId({})", self.0)
    }
}

impl std::fmt::Display for NodeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl<NodeData, AlgoNodeData> Node<NodeData, AlgoNodeData>
where
    AlgoNodeData: Default,
{
    pub(super) fn new(id: NodeId, data: NodeData) -> Self {
        Self {
            id,
            incoming: HashMap::new(),
            outgoing: HashMap::new(),
            data,
            algorithm_data: Default::default(),
        }
    }
}
