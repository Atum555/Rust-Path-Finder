use crate::node::NodeId;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct EdgeId(pub u64);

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
pub struct Edge<EdgeData, AlgoEdgeData> {
    id: EdgeId,
    from: NodeId,
    to: NodeId,
    reverse: Option<EdgeId>,

    data: EdgeData,
    algorithm_data: AlgoEdgeData,
}

impl<EdgeData, AlgoEdgeData> Edge<EdgeData, AlgoEdgeData>
where
    AlgoEdgeData: Default,
{
    fn new(id: EdgeId, from: NodeId, to: NodeId, data: EdgeData) -> Self {
        Self {
            id,
            from,
            to,
            reverse: None,
            data,
            algorithm_data: Default::default(),
        }
    }
}
