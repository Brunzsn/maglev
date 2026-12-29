use std::collections::BTreeMap;

use crate::style::LayoutStyle;

/// Index of a node inside a `LayoutTree`.
pub type NodeId = u32;
/// Interned key for a leaf measure request (text run, image, ...).
pub type MeasureKey = u32;

/// A width/height pair in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

impl Size {
    pub const ZERO: Self = Self {
        width: 0.0,
        height: 0.0,
    };

    pub const fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }
}

/// A positioned rectangle in window coordinates (logical pixels).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub const fn size(&self) -> Size {
        Size::new(self.width, self.height)
    }

    /// Point containment in window coordinates (half-open on the far edges).
    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.width && y < self.y + self.height
    }
}

/// One node of the layout tree.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LayoutNode {
    pub style: LayoutStyle,
    pub children: Vec<NodeId>,
    /// Present for leaf content that needs external measurement.
    pub measure: Option<MeasureKey>,
}

impl LayoutNode {
    pub fn container(style: LayoutStyle, children: Vec<NodeId>) -> Self {
        Self {
            style,
            children,
            measure: None,
        }
    }

    pub fn leaf(style: LayoutStyle, measure: Option<MeasureKey>) -> Self {
        Self {
            style,
            children: Vec::new(),
            measure,
        }
    }
}

/// External measurement for leaf content (text shaping, image intrinsic size).
pub trait Measure {
    fn measure(&self, key: MeasureKey, available: Size) -> Size;
}

/// Flat arena of layout nodes.
#[derive(Debug, Clone, Default)]
pub struct LayoutTree {
    nodes: Vec<LayoutNode>,
}

impl LayoutTree {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_node(&mut self, node: LayoutNode) -> NodeId {
        let id = self.nodes.len() as NodeId;
        self.nodes.push(node);
        id
    }

    pub fn node(&self, id: NodeId) -> Option<&LayoutNode> {
        self.nodes.get(id as usize)
    }

    pub fn node_mut(&mut self, id: NodeId) -> Option<&mut LayoutNode> {
        self.nodes.get_mut(id as usize)
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}

/// Result of a layout pass: node rectangles keyed by id.
pub type LayoutRects = BTreeMap<NodeId, Rect>;

#[cfg(test)]
mod tests {
    use super::{LayoutNode, LayoutTree, Rect, Size};

    #[test]
    fn rect_contains_and_size() {
        let rect = Rect::new(10.0, 20.0, 100.0, 50.0);
        assert!(rect.contains(10.0, 20.0));
        assert!(rect.contains(109.9, 69.9));
        assert!(!rect.contains(110.0, 20.0));
        assert_eq!(rect.size(), Size::new(100.0, 50.0));
    }

    #[test]
    fn tree_stores_nodes_by_id() {
        let mut tree = LayoutTree::new();
        assert!(tree.is_empty());
        let id = tree.add_node(LayoutNode::default());
        assert_eq!(id, 0);
        assert_eq!(tree.len(), 1);
        assert!(tree.node_mut(id).is_some());
    }
}
