/// Primitive kinds implemented in Rust and exported by `maglev.ui`
/// (SPEC §6). `row`, `col` and `stack` lower to `Box`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Primitive {
    Box,
    Spacer,
    Text,
    Image,
    Icon,
    ScrollArea,
    TextInput,
    Overlay,
    DragRegion,
    WindowButtons,
}

impl Primitive {
    pub const ALL: [Primitive; 10] = [
        Primitive::Box,
        Primitive::Spacer,
        Primitive::Text,
        Primitive::Image,
        Primitive::Icon,
        Primitive::ScrollArea,
        Primitive::TextInput,
        Primitive::Overlay,
        Primitive::DragRegion,
        Primitive::WindowButtons,
    ];

    /// Constructor name in `maglev.ui`.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Box => "box",
            Self::Spacer => "spacer",
            Self::Text => "text",
            Self::Image => "image",
            Self::Icon => "icon",
            Self::ScrollArea => "scroll_area",
            Self::TextInput => "text_input",
            Self::Overlay => "overlay",
            Self::DragRegion => "drag_region",
            Self::WindowButtons => "window_buttons",
        }
    }
}

/// Stable widget identity inside the mounted tree (keyed children, focus,
/// event targets).
pub type NodeId = u64;

/// Skeleton of a mounted primitive node; the real node stores props, reactive
/// bindings, style, layout output and children (TODO(impl)).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WidgetNode {
    pub id: NodeId,
    pub primitive: Primitive,
}

impl WidgetNode {
    pub fn new(id: NodeId, primitive: Primitive) -> Self {
        Self { id, primitive }
    }
}
