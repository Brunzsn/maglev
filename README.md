# Maglev

**A GUI framework for the [Levitas](../Levitas) language.**

Maglev is a native Rust GUI library delivered to Levitas as a dynamic native
plugin (Levitas plugin ABI v2, `maglev.dll`). Scripts import it as the package
`maglev` with three submodules:

| Import | Kind | Contents |
|---|---|---|
| `maglev.core` | native (Rust) | reactive runtime, window handle, `run`, error hook |
| `maglev.ui` | native (Rust) | headless UI primitives, styles, themes, motion objects |
| `maglev.component` | Levitas source | prebuilt battery components (`Button`, `TextField`, `DataGrid`, ...) |

```levitas
import maglev.core as core
import maglev.ui as ui
from maglev.component import Button

styles = ui.style({
    "root":  {"display": "flex", "flex_direction": "column", "gap": 12, "padding": 24,
              "background_color": ui.light.bg, "border_radius": ui.light.radius_lg},
    "title": {"font_size": 20, "font_weight": 600, "color": ui.light.text},
})

function Counter(initial = 0) {
    count = core.state(initial)
    return ui.box(style: styles.root, children: [
        ui.text(() => f"Clicked {count.get()} times", style: styles.title),
        Button("Click me", on_click: () => count.set(count.get() + 1)),
    ])
}

win = core.window({"title": "Maglev Counter", "size": [480, 320]})
core.run(win, Counter())
```

> The snippet is the **target API** from `SPEC.md`; it cannot run yet. Native
> keyword arguments have landed in Levitas (ABI v2, `export_module!` parameter
> names); mixed Rust + Levitas libraries are still pending
> (`LEVITAS_CHANGES.md` §1).

## Status: scaffolding

This repository currently holds the design documents plus a compilable
workspace of lightweight **stubs**. Every crate compiles, the trivial unit
tests pass, and the module trees/types sketch the intended architecture - but
no window opens and no pixels are drawn yet.

## Design in one breath

- **Retained, fine-grained reactive** UI in Svelte 5 spirit: component
  functions run once; props can be reactive thunks; signals drive per-binding
  updates; one batched flush per callback; on-demand frame rendering (idle
  window costs ~0% CPU).
- **No markup language.** UI is Levitas-native code: call-style constructors
  with keyword arguments (`ui.box(style: ..., children: [...])`).
- **Headless primitives in Rust, batteries in Levitas.** `maglev.ui` exposes
  unstyled primitives (`box`, `text`, `image`, `icon`, `scroll_area`,
  `text_input`, `overlay`, custom-chrome helpers); `maglev.component` builds
  batteries on top with minimal token-based defaults.
- **StyleX-style CSS in Levitas syntax**: style tables + inline style maps,
  snake_case CSS keys, state keys (`:hover`, `:active`, `:focus`, ...),
  live theme token handles (`ui.light.accent`) resolved through the active
  theme at paint time.
- **Runtime-swappable themes**: `ui.light`, `ui.dark`,
  `ui.define_theme(overrides, base: ...)`, `ui.set_theme(t)`.
- **Own 2D renderer on wgpu**: rounded rects, borders, gradients, shadows,
  layers, clipping, transforms (incl. glyphs), blur/effects, images and SVG;
  text layout is a pluggable trait scaffolded with cosmic-text.
- **CSS layout engine (taffy) + helpers** (`row`, `col`, `stack`, `spacer`).
- **Motion**: `ui.transition(...)` wrappers, global named keyframes, declarative
  `enter`/`exit` presence, opt-in `animate_layout`, scroll physics.
- **Windows 11 first**: single window, native chrome by default with opt-in
  custom decorations, Mica/Acrylic/Tabbed backdrops, per-monitor DPI,
  clipboard, drag & drop, IME, global hotkeys, system theme/accent detection.
- **Errors are serious**: compile-catchable where static; uncaught runtime
  errors are panic-like (observer hook, trace, teardown, nonzero exit).
- **Extensible in Rust**: public `Widget` trait in `maglev-widgets`.

## Workspace layout

```
Maglev/
├─ Cargo.toml                  workspace (v0.1.0, edition 2024, MIT)
├─ README.md                   this file
├─ SPEC.md                     normative public API & behaviour contract
├─ ARCHITECTURE.md             crate boundaries, pipelines, stub map
├─ LEVITAS_CHANGES.md          Levitas-side prerequisites (memo)
├─ AGENTS.md                   build/check rules for coding agents
├─ .github/workflows/ci.yml    Windows CI (fmt, clippy, check, test)
├─ crates/
│  ├─ maglev/                  plugin crate: cdylib + rlib, Levitas adapter (native maglev.core; maglev.ui planned)
│  ├─ maglev-reactive/         signals, derived, effects, batch, scheduler, reserved context
│  ├─ maglev-style/            style maps, values, transitions, themes, tokens
│  ├─ maglev-layout/           taffy wrapper (stub): layout styles, tree, measure
│  ├─ maglev-text/             pluggable text layout trait + cosmic-text backend stub, fonts
│  ├─ maglev-render/           custom wgpu 2D renderer stub, scene, headless snapshots
│  ├─ maglev-motion/           keyframes, animation specs, presence, scroll physics
│  ├─ maglev-platform/         winit/Win32 layer stub: window options, events, integrations
│  ├─ maglev-widgets/          public Widget trait, primitives, events, focus
│  ├─ maglev-engine/           glue: reactive scheduler, frame scheduler, error policy, window model
│  └─ maglev-compiler/         reserved placeholder (macros / compiler hook / lint)
└─ lv/maglev/component/        pure-Levitas battery sources (stubs)
```

## Checking the workspace

```powershell
# list our packages explicitly: `cargo fmt --all` would follow the path
# dependency and reformat the sibling ../Levitas checkout
cargo fmt -p maglev -p maglev-reactive -p maglev-style -p maglev-layout -p maglev-text -p maglev-render -p maglev-motion -p maglev-platform -p maglev-widgets -p maglev-engine -p maglev-compiler -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo check --workspace --all-targets
cargo test --workspace
```

The `maglev` plugin crate resolves `levitas-plugin` from `../Levitas/crates/plugin`
(sibling checkout, same convention as the `levitate` repository).

## Documents

- [`SPEC.md`](SPEC.md) - what Maglev promises to Levitas programs.
- [`ARCHITECTURE.md`](ARCHITECTURE.md) - how the crates fit together.
- [`LEVITAS_CHANGES.md`](LEVITAS_CHANGES.md) - what Levitas must grow first.

## License

MIT
