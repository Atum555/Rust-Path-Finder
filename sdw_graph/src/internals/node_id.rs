use std::{fmt::Display, ops::AddAssign};

use crate::{Graph, GraphError, Node, internals::edge_id::AsEdge};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct NodeId(pub u64);

impl std::fmt::Debug for NodeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // always print inline, even if f.alternate() is true
        write!(f, "NodeId({})", self.0)
    }
}

impl Display for NodeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<u64> for NodeId {
    fn from(id: u64) -> Self {
        NodeId(id)
    }
}

impl From<NodeId> for u64 {
    fn from(node_id: NodeId) -> Self {
        node_id.0
    }
}

impl AddAssign<u64> for NodeId {
    fn add_assign(&mut self, other: u64) {
        self.0 += other;
    }
}

pub trait AsNode<'g, N> {
    fn as_node<E>(&'g self, graph: &'g Graph<N, E>) -> Result<&'g Node<N>, GraphError>;
    fn as_node_mut<E>(
        &'g mut self,
        graph: &'g mut Graph<N, E>,
    ) -> Result<&'g mut Node<N>, GraphError>;
}

impl<'g, N> AsNode<'g, N> for Node<N> {
    fn as_node<E>(&'g self, _: &'g Graph<N, E>) -> Result<&'g Node<N>, GraphError> {
        Ok(self)
    }

    fn as_node_mut<E>(&'g mut self, _: &'g mut Graph<N, E>) -> Result<&'g mut Node<N>, GraphError> {
        Ok(self)
    }
}

impl<'g, N> AsNode<'g, N> for NodeId {
    fn as_node<E>(&'g self, graph: &'g Graph<N, E>) -> Result<&'g Node<N>, GraphError> {
        graph.node(*self)
    }

    fn as_node_mut<E>(
        &'g mut self,
        graph: &'g mut Graph<N, E>,
    ) -> Result<&'g mut Node<N>, GraphError> {
        graph.node_mut(*self)
    }
}
