mod dijkstra;
mod weight;

use crate::graph::EdgeId;

#[derive(Debug, Default)]
pub(super) struct AlgoNodeData {
    visited: bool,
    processing: bool,
    distance: f64,
    path: Option<EdgeId>,
}

#[derive(Debug, Default)]
pub(super) struct AlgoEdgeData {
    selected: bool,
}
