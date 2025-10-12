use std::collections::HashMap;

use crate::{EdgeId, NodeId, Weight};

#[derive(Debug)]
pub struct Node<T> {
    // Internal Node data
    id: NodeId,
    data: T,

    // Connections
    pub incoming: HashMap<NodeId, EdgeId>,
    pub outgoing: HashMap<NodeId, EdgeId>,

    // Algorithm Data
    pub distance: Weight,
    pub predecessor: Option<NodeId>,
}

impl<T> Node<T> {
    pub fn new(id: NodeId, data: T) -> Self {
        Self {
            id,
            data: data,
            incoming: HashMap::new(),
            outgoing: HashMap::new(),
            distance: Weight::default(),
            predecessor: None,
        }
    }

    pub fn id(&self) -> NodeId {
        self.id
    }

    pub fn data(&self) -> &T {
        &self.data
    }
}
