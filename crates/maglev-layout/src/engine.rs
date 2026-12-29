use crate::tree::{LayoutRects, LayoutTree, Measure, Size};

/// Computes node rectangles for `tree` inside `viewport`.
///
/// TODO(impl): mirror `LayoutTree` into a taffy tree, wire `Measure` for leaf
/// nodes, run layout and copy absolute rects back.
pub fn compute(tree: &mut LayoutTree, viewport: Size, measure: &dyn Measure) -> LayoutRects {
    let _ = (tree, viewport, measure);
    LayoutRects::new()
}

#[cfg(test)]
mod tests {
    use super::compute;
    use crate::tree::{LayoutNode, LayoutTree, Measure, MeasureKey, Size};

    struct ZeroMeasure;

    impl Measure for ZeroMeasure {
        fn measure(&self, _key: MeasureKey, _available: Size) -> Size {
            Size::ZERO
        }
    }

    #[test]
    fn compute_is_an_empty_scaffold() {
        let mut tree = LayoutTree::new();
        tree.add_node(LayoutNode::default());
        let rects = compute(&mut tree, Size::new(800.0, 600.0), &ZeroMeasure);
        assert!(rects.is_empty());
    }
}
