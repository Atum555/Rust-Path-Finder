use crate::algorithms::AlgoEdgeData;

use super::node::NodeId;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct EdgeId(u64);

impl EdgeId {
    pub(super) fn increment(&mut self) {
        self.0 += 1;
    }
}

impl std::fmt::Debug for EdgeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // always print inline, even if f.alternate() is true
        write!(f, "EdgeId({})", self.0)
    }
}

impl std::fmt::Display for EdgeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug)]
pub struct Edge<E> {
    id: EdgeId,
    from: NodeId,
    to: NodeId,
    reverse: Option<EdgeId>,

    data: E,
    algorithm_data: AlgoEdgeData,
}

impl<E> Edge<E> {
    pub(super) fn new(id: EdgeId, from: NodeId, to: NodeId, data: E) -> Self {
        Self {
            id,
            from,
            to,
            reverse: None,
            data,
            algorithm_data: Default::default(),
        }
    }

    pub(super) fn set_reverse(&mut self, reverse_edge_id: EdgeId) {
        self.reverse = Some(reverse_edge_id);
    }

    pub fn data(&self) -> &E {
        &self.data
    }
}
