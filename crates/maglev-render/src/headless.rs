use crate::renderer::Renderer;
use crate::scene::{DrawOp, Scene};

/// Snapshot produced by the headless harness (SPEC §13): golden PNG pixels and
/// the structural JSON dump.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    /// Golden PNG bytes. `None` until the wgpu headless backend lands (TODO(impl)).
    pub png: Option<Vec<u8>>,
    /// Deterministic structural dump of the rendered scene.
    pub json: String,
}

/// Deterministic headless harness: fixed DPI 1.0, fixed clock, fixed fonts.
#[derive(Debug, Clone)]
pub struct HeadlessHarness {
    pub dpi: f32,
    pub clock_ms: u64,
    renderer: Renderer,
}

impl Default for HeadlessHarness {
    fn default() -> Self {
        Self::new()
    }
}

impl HeadlessHarness {
    pub fn new() -> Self {
        Self {
            dpi: 1.0,
            clock_ms: 0,
            renderer: Renderer::new(),
        }
    }

    /// Advances the deterministic clock (animation fixtures).
    pub fn advance(&mut self, dt_ms: u64) {
        self.clock_ms = self.clock_ms.saturating_add(dt_ms);
    }

    /// Renders `scene` and returns its snapshot.
    ///
    /// TODO(impl): rasterize through the headless wgpu backend and encode PNG.
    pub fn snapshot(&mut self, scene: &Scene) -> Snapshot {
        self.renderer.render_scene(scene);
        Snapshot {
            png: None,
            json: scene_json(scene),
        }
    }
}

fn num(value: f32) -> String {
    format!("{value:.3}")
}

fn op_json(op: &DrawOp) -> String {
    match op {
        DrawOp::Quad {
            rect,
            radius,
            border_width,
            ..
        } => format!(
            r#"{{"kind":"quad","x":{},"y":{},"w":{},"h":{},"radius":{},"border":{}}}"#,
            num(rect.x),
            num(rect.y),
            num(rect.width),
            num(rect.height),
            num(*radius),
            num(*border_width)
        ),
        DrawOp::Shadow {
            rect,
            blur,
            offset_x,
            offset_y,
            ..
        } => format!(
            r#"{{"kind":"shadow","x":{},"y":{},"w":{},"h":{},"blur":{},"dx":{},"dy":{}}}"#,
            num(rect.x),
            num(rect.y),
            num(rect.width),
            num(rect.height),
            num(*blur),
            num(*offset_x),
            num(*offset_y)
        ),
        DrawOp::Gradient { rect, stops, .. } => format!(
            r#"{{"kind":"gradient","x":{},"y":{},"w":{},"h":{},"stops":{}}}"#,
            num(rect.x),
            num(rect.y),
            num(rect.width),
            num(rect.height),
            stops.len()
        ),
        DrawOp::Glyphs { x, y, text, .. } => {
            let glyph_count: usize = text.lines.iter().map(|line| line.glyphs.len()).sum();
            format!(
                r#"{{"kind":"glyphs","x":{},"y":{},"glyphs":{}}}"#,
                num(*x),
                num(*y),
                glyph_count
            )
        }
        DrawOp::Image { rect, fit, .. } => format!(
            r#"{{"kind":"image","x":{},"y":{},"w":{},"h":{},"fit":"{}"}}"#,
            num(rect.x),
            num(rect.y),
            num(rect.width),
            num(rect.height),
            fit.name()
        ),
        DrawOp::SvgPath { fill, stroke, .. } => format!(
            r#"{{"kind":"svg_path","fill":{},"stroke":{}}}"#,
            fill.is_some(),
            stroke.is_some()
        ),
        DrawOp::BackdropBlur { rect, sigma, .. } => format!(
            r#"{{"kind":"blur","x":{},"y":{},"w":{},"h":{},"sigma":{}}}"#,
            num(rect.x),
            num(rect.y),
            num(rect.width),
            num(rect.height),
            num(*sigma)
        ),
    }
}

/// Deterministic structural dump of a scene: layers -> op summaries.
/// Used for JSON snapshot diffs (SPEC §13).
pub fn scene_json(scene: &Scene) -> String {
    let mut out = String::from(r#"{"layers":["#);
    for (layer_index, layer) in scene.layers.iter().enumerate() {
        if layer_index > 0 {
            out.push(',');
        }
        let blur = layer.blur_sigma.map_or_else(|| "null".to_owned(), num);
        out.push_str(&format!(
            r#"{{"opacity":{},"blur_sigma":{},"clipped":{},"ops":["#,
            num(layer.opacity),
            blur,
            layer.clip.is_some()
        ));
        for (op_index, op) in layer.ops.iter().enumerate() {
            if op_index > 0 {
                out.push(',');
            }
            out.push_str(&op_json(op));
        }
        out.push_str("]}");
    }
    out.push_str("]}");
    out
}

#[cfg(test)]
mod tests {
    use super::HeadlessHarness;
    use crate::scene::{DrawOp, Layer, RectF, Scene};
    use maglev_style::Color;

    #[test]
    fn snapshot_json_is_deterministic() {
        let mut scene = Scene::new();
        let mut layer = Layer::default();
        layer.ops.push(DrawOp::Quad {
            rect: RectF::new(0.0, 0.0, 100.0, 40.0),
            color: Color::WHITE,
            radius: 8.0,
            border_width: 1.0,
            border_color: Color::BLACK,
        });
        scene.push_layer(layer);

        let mut harness = HeadlessHarness::new();
        harness.advance(16);
        let snapshot = harness.snapshot(&scene);
        assert_eq!(snapshot.png, None);
        assert_eq!(
            snapshot.json,
            r#"{"layers":[{"opacity":1.000,"blur_sigma":null,"clipped":false,"ops":[{"kind":"quad","x":0.000,"y":0.000,"w":100.000,"h":40.000,"radius":8.000,"border":1.000}]}]}"#
        );
    }
}
