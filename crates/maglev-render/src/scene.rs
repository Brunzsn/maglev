use maglev_style::Color;
use maglev_text::ShapedText;

/// Axis-aligned rectangle in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl RectF {
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

/// 2D affine transform (translate, scale, rotate, skew). Applies to geometry
/// and to glyph quads alike (SPEC §8.4, §9).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    pub translate_x: f32,
    pub translate_y: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub rotate_rad: f32,
    pub skew_x_rad: f32,
    pub skew_y_rad: f32,
}

impl Default for Transform {
    fn default() -> Self {
        Self::identity()
    }
}

impl Transform {
    pub const fn identity() -> Self {
        Self {
            translate_x: 0.0,
            translate_y: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            rotate_rad: 0.0,
            skew_x_rad: 0.0,
            skew_y_rad: 0.0,
        }
    }

    pub fn is_identity(&self) -> bool {
        *self == Self::identity()
    }
}

/// Rounded-rectangle clip region.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoundedClip {
    pub rect: RectF,
    pub radius: f32,
}

/// How an image is fitted into its layout box (SPEC §6.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFit {
    Cover,
    Contain,
    Fill,
    None,
}

impl ImageFit {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Cover => "cover",
            Self::Contain => "contain",
            Self::Fill => "fill",
            Self::None => "none",
        }
    }
}

/// Source pixels/text for image and SVG-icon drawing.
#[derive(Debug, Clone, PartialEq)]
pub enum ImageSource {
    /// Encoded raster bytes (PNG, JPEG, WebP, GIF).
    Encoded(Vec<u8>),
    /// SVG markup (images and monochrome icons).
    Svg(String),
}

/// Direction of a linear gradient.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GradientDirection {
    ToRight,
    ToBottom,
    ToBottomRight,
}

/// One draw command inside a layer.
#[derive(Debug, Clone, PartialEq)]
pub enum DrawOp {
    /// Rounded/bordered box (SPEC §8.4 box-model essentials).
    Quad {
        rect: RectF,
        color: Color,
        radius: f32,
        border_width: f32,
        border_color: Color,
    },
    /// Drop shadow (box_shadow).
    Shadow {
        rect: RectF,
        radius: f32,
        blur: f32,
        offset_x: f32,
        offset_y: f32,
        color: Color,
    },
    /// Linear gradient fill (background: linear-gradient(...)).
    Gradient {
        rect: RectF,
        radius: f32,
        direction: GradientDirection,
        stops: Vec<(f32, Color)>,
    },
    /// Shaped text run drawn with a glyph atlas.
    Glyphs {
        x: f32,
        y: f32,
        text: ShapedText,
        color: Color,
    },
    /// Raster image or SVG image.
    Image {
        rect: RectF,
        source: ImageSource,
        fit: ImageFit,
    },
    /// Internal SVG path fill/stroke (icons / SVG images only; not a script canvas).
    SvgPath {
        path: String,
        fill: Option<Color>,
        stroke: Option<(Color, f32)>,
    },
    /// Blurs whatever is already drawn behind this rect (backdrop_filter: blur(...)).
    BackdropBlur {
        rect: RectF,
        radius: f32,
        sigma: f32,
    },
}

/// A composited layer: ops + opacity + transform + clip + optional blur.
#[derive(Debug, Clone, PartialEq)]
pub struct Layer {
    pub ops: Vec<DrawOp>,
    pub opacity: f32,
    pub transform: Transform,
    pub clip: Option<RoundedClip>,
    /// When set, the layer renders offscreen and is blurred by `sigma` before
    /// being composited (filter: blur(...)).
    pub blur_sigma: Option<f32>,
}

impl Default for Layer {
    fn default() -> Self {
        Self {
            ops: Vec::new(),
            opacity: 1.0,
            transform: Transform::identity(),
            clip: None,
            blur_sigma: None,
        }
    }
}

/// The frame display list.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Scene {
    pub layers: Vec<Layer>,
}

impl Scene {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push_layer(&mut self, layer: Layer) {
        self.layers.push(layer);
    }
}
