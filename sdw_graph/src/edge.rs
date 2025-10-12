use crate::{EdgeId, NodeId};

#[derive(Debug)]
pub struct Edge<T> {
    // Internal Edge data
    id: EdgeId,
    data: T,

    // Connections - IDs of connecting Nodes
    from: NodeId,
    to: NodeId,

    // Reverse Edge
    reverse: Option<EdgeId>,
}

impl<T> Edge<T> {
    pub fn new(id: EdgeId, from: NodeId, to: NodeId, data: T) -> Self {
        Self {
            id,
            from,
            to,
            data,
            reverse: None,
        }
    }

    pub fn id(&self) -> EdgeId {
        self.id
    }

    pub fn data(&self) -> &T {
        &self.data
    }

    pub fn from(&self) -> NodeId {
        self.from
    }

    pub fn to(&self) -> NodeId {
        self.to
    }

    pub fn reverse(&self) -> Option<EdgeId> {
        self.reverse
    }

    pub fn set_reverse(&mut self, reverse: EdgeId) {
        self.reverse = Some(reverse);
    }

    pub fn clear_reverse(&mut self) {
        self.reverse = None;
    }
}
