# Maglev Architecture

This document describes crate boundaries, data flow and the implementation
plan behind `SPEC.md`. The workspace is currently **scaffolding**: every crate
compiles as a lightweight stub and the types/signatures sketch the intended
architecture. Sections marked **Stub** name what is not implemented yet.

## 1. Layers at a glance

```
                        Levitas script (.lv)
                              │
          ┌───────────────────┼────────────────────────┐
          ▼                   ▼                        ▼
   maglev.core (native)  maglev.ui (native)    maglev.component (.lv source)
   reactive runtime      primitives, styles,   Button, TextField, DataGrid, ...
   window, run, hooks    themes, motion values        │
          │                   │                        │ (composes ui primitives)
          └─────────┬─────────┴────────────────────────┘
                    ▼
        ┌───────────────────────┐
        │  maglev (plugin crate)│  levitas-plugin SDK: host values, callbacks,
        │  cdylib: maglev.dll   │  task_spawn, error kinds   [ABI v2]
        └───────────┬───────────┘
                    ▼
        ┌───────────────────────┐
        │   maglev-engine       │  mount tree, dirty tracking, frame scheduler,
        │   (pure Rust glue)    │  error policy, reactive <-> UI invalidation
        └───────────┬───────────┘
     ┌──────────┬───┴────┬─────────────┬──────────────┬───────────────┐
     ▼          ▼        ▼             ▼              ▼               ▼
 reactive    style    widgets       motion        layout          text
     │          │        │             │              │               │
     │          │        └──────┬──────┴──────────────┴───────────────┘
     │          │               ▼
     │          │            render (wgpu 2D: scene, batches, layers, effects, glyphs)
     │          │               │
     └──────────┴───────────────┴──────────────► platform (winit + Win32/DWM:
                                                   window, events, input, DPI, clipboard,
                                                   DnD, IME, hotkeys, system theme)
        maglev-compiler: reserved placeholder (future macros/compiler hook/lint)
```

Only the `maglev` plugin crate knows about Levitas. Every engine crate is pure
Rust (no Levitas dependency, no `unsafe`), so the engine can be unit-tested,
benchmarked and reused standalone; the plugin adapter is a thin shim.

## 2. Crate map

| Crate | Role | Key items (stubbed) | Planned external deps |
|---|---|---|---|
| `maglev` | Levitas plugin cdylib + rlib (ABI v2); exports native `maglev.core` (and `maglev.ui` once multi-module packages exist); host values, callbacks, error policy wiring, keyword parameter names | `Signal` host type (working get/set/update), `export_module!` for `maglev.core` with declared parameter names on all 10 exports, `ui_module` export manifest | `levitas-plugin` (path `../Levitas/crates/plugin`) |
| `maglev-reactive` | Reactive graph: signals, derived, effects, batching, scheduler, reserved context | `Signal` (working storage), `Derived`, `Effect`, `batch`, `untrack`, `Scheduler`, `context` (reserved) | none |
| `maglev-style` | Style values, style maps, tables, transitions, colors, themes and live token handles | `Color` (hex parsing works), `StyleValue`, `StyleMap`, `StyleSheet`, `TransitionSpec`, `Easing`, `TokenHandle`, `Theme` (`light`/`dark` tables, `define_theme`, `value`) | none |
| `maglev-layout` | Layout model on top of taffy (CSS flex/grid/block) | `LayoutStyle`, `Dimension`, `Edges`, `LayoutTree`, `Measure` trait, `compute` stub | `taffy` |
| `maglev-text` | Pluggable text layout/shaping trait + font registry | `TextLayout` trait, `CosmicTextBackend` stub, `FontRegistry` (system default + `load_font` stub), `TextStyle`, `ShapedText`, `Glyph` | `cosmic-text`, `swash`, `fontdb` |
| `maglev-render` | Custom 2D renderer directly on wgpu; display list, batching, layers, effects, glyph atlas, image/SVG painting; headless snapshot harness | `Scene`, `Layer`, `DrawOp`, `Transform`, `ClipShape`, `Renderer` stub, `HeadlessHarness`, `Snapshot` (JSON dump works, PNG `TODO`) | `wgpu`, `bytemuck`, `pollster`, `image`, `resvg`/`usvg` |
| `maglev-motion` | Transitions runtime helpers, named keyframes registry, animation shorthand parser, presence state, layout-animation spec, scroll physics | `KeyframesRegistry`, `AnimationSpec` + `parse_animation` (works), `PresenceState`, `ScrollPhysics`, `decay_velocity` | none |
| `maglev-platform` | Windows 11 platform layer: window creation/options, event loop, input/events, per-monitor DPI, DWM backdrops, custom-chrome drag/snap, clipboard, DnD, IME, global hotkeys, system theme/accent | `WindowOptions`, `Backdrop`, `WindowCommand`, `PlatformEvent`, `KeyEvent`, `MouseButton`, `Modifiers`, `Clipboard` trait, `DropData`, `Accelerator` + `parse` (works), `ImeEvent`, `SystemAppearance` | `winit`, `windows` (Win32/DWM) |
| `maglev-widgets` | Public `Widget` trait, primitive node model, event kinds + handler prop names, focus state | `Widget` trait, `MeasureCtx`, `PaintCtx`, `EventCtx`, `EventResult`, `WidgetEvent`, `WidgetEventKind` (+ `prop_name`), `Primitive`, `WidgetNode`, `FocusState` | none |
| `maglev-engine` | Pure-Rust runtime glue: mount tree, dirty propagation, frame scheduler, window model, panic policy + observer hooks | `Engine`, `FrameScheduler`, `Invalidation`, `WindowModel`, `WindowState`, `ErrorPolicy`, `ErrorInfo`, `ErrorOrigin` | none |
| `maglev-compiler` | Reserved placeholder for Levitas-direction compiler integration (macros, compiler hook, lints) | `RESERVED_PURPOSE` docs only | TBD |

Internal dependency edges (all workspace path dependencies):

```
maglev            -> maglev-reactive, maglev-style, maglev-engine, levitas-plugin
maglev-engine     -> maglev-reactive, maglev-style, maglev-layout, maglev-text,
                     maglev-render, maglev-motion, maglev-platform, maglev-widgets
maglev-widgets    -> maglev-style, maglev-layout, maglev-text, maglev-render
maglev-render     -> maglev-style, maglev-text
maglev-layout     -> maglev-style
maglev-motion     -> maglev-style
maglev-platform   -> maglev-style (Color for background/accent)
others            -> (no internal dependencies)
```

## 3. Startup and run loop

1. `import maglev.core` loads `maglev.dll` (Levitas plugin loader; the
   package-level resolution of `maglev.core`/`maglev.ui`/`maglev.component` is
   `LEVITAS_CHANGES.md` §1).
2. Script builds reactive state and a widget tree, creates a window handle
   with `core.window({...})`.
3. `core.run(win, root)` (blocking native call on the isolate thread):
   - validates/consumes window options, creates the Win32 window through
     `maglev-platform`, applies DWM backdrop and DPI settings;
   - mounts `root` in the engine's widget tree, registers the reactive
     bindings/thunks, runs `on_mount` hooks (bottom-up);
   - performs the first flush + layout + paint, requests a frame;
   - enters the loop: pump Windows messages -> translate to `PlatformEvent` ->
     dispatch to widget handlers -> flush reactive work -> invalidate ->
     layout/paint if dirty -> render on vsync if a frame was requested;
   - calls the Levitas host event-loop hook every iteration so async tasks
     progress (`LEVITAS_CHANGES.md` §3).
4. Close flow: `on_close_requested` may veto; otherwise the window is
   destroyed, `on_closed` runs, the mount tree is unmounted (`on_destroy`
   hooks), the reactive runtime is disposed and `run` returns `{"code": 0}`.

**Stub:** none of this loop exists yet; `maglev-engine::Engine::tick` only
demonstrates the dirty-flag hand-off between the reactive scheduler and the
frame scheduler.

## 4. Reactive pipeline

- **Signals** (`maglev-reactive::signal`) store one value behind `Rc<RefCell<T>>`.
  `Signal<T>` is `Clone` via `Rc`; the adapter maps it to a host value
  (`"signal"`) whose methods are `get`, `set`, `update`.
- **Tracking** (TODO(impl)): a thread-local observer stack records reads while a
  derived/effect/thunk/binding evaluates. `untrack` suspends recording.
- **Dirty propagation** (TODO(impl)): `set` marks direct subscribers dirty and
  queues effects. External writes happen only on the UI isolate, so plain
  `Rc`/`RefCell` graphs are enough (no cross-thread atomics).
- **Batching** (`batch.rs`, `Scheduler`): writes mark dirty; flushing happens at
  the end of the current callback/batch. `maglev-engine::Engine` owns the
  boundary: platform event -> callback -> `Scheduler::flush` -> invalidation.
- **Bindings**: each dynamic prop thunk (`SPEC.md` §4.6) is a tracked
  computation owned by the widget node. When it re-runs, only that prop is
  patched; style/layout/paint flags are set according to what changed.
- **Context** (`context.rs`): reserved for the compiler layer (`provide` /
  `inject` scoped to component instances); deliberately absent from the runtime
  API.

## 5. Style system

- `StyleValue` is the resolved leaf: number, string, `Color`, `TokenHandle`, or
  `Transition { value, spec }`. `StyleMap` is an ordered key -> value table
  (state keys, `enter`, `exit`, and `animation` included); `StyleMap::merge`
  deep-merges nested blocks left to right.
- `StyleSheet` is what `ui.style({...})` returns; `styles.root` yields one
  `StyleMap`.
- **Resolution** (`maglev-style` TODO(impl)): after state keys are applied for
  the widget's current interaction state, `TokenHandle`s are resolved through
  the **active theme** at paint time. Because tokens are role references, a
  `ui.set_theme` swap simply invalidates paint for widgets using tokens.
- **Transitions** are carried inside the value (`ui.transition(value, spec)`).
  The motion runtime keeps the previously rendered value per (widget,
  property) and interpolates when the resolved target changes.
- Palette/scale defaults live in `Theme::light()` / `Theme::dark()`;
  `define_theme(overrides, base)` clones the base and replaces roles.

## 6. Layout

- `maglev-layout` is a thin model over **taffy** (planned): `LayoutStyle` is the
  layout-relevant projection of a resolved `StyleMap` (`from_style_map`, stub).
- Nodes form a flat `LayoutTree` with `NodeId` indices; leaf content (text,
  images) is measured through the `Measure` trait keyed by interned measure
  requests so taffy's cache works.
- Convenience helpers lower to `box`: `row` = flex row, `col` = flex column,
  `spacer` = flex-grow 1, `stack` = single-cell grid / overlapping children.

## 7. Text

- `maglev-text` defines `TextLayout` (shape + break + measure) and value types
  (`TextStyle`, `ShapedText`, `ShapedLine`, `Glyph`). The default backend is
  cosmic-text (+ swash for glyph rasterization), kept behind the trait so it can
  be swapped.
- `FontRegistry` starts with the Windows system UI family and grows through
  `ui.load_font(path)`.
- The text input primitive owns editing state (caret, selection, IME preedit,
  undo/redo, clipboard, hit-testing between point and text index) on top of the
  shaping backend.

## 8. Renderer

- `maglev-render` builds a `Scene` of `Layer`s. Each layer has opacity, an
  affine `Transform` (translate/scale/rotate/skew - applied to geometry *and*
  glyph quads), a rounded-rect `ClipShape`, and an optional blur sigma for
  offscreen compositing.
- `DrawOp` variants cover the agreed feature set: rounded/bordered quads,
  shadows, linear/radial gradients, glyph runs, images, SVG icon paths, and
  backdrop blur. Vector-path drawing is internal (SVG icon/image painting only),
  never a script-facing canvas API.
- **wgpu plan** (TODO(impl)): instanced rounded-rect pipeline with SDF
  antialiasing; gradient pipeline; glyph atlas pipeline; offscreen layer targets
  for blur/backdrop blur; simple batcher sorted by pipeline/target; damage-free
  full-frame redraw per requested frame (on-demand scheduling keeps idle cost at
  zero). All shader/pipeline code stays inside this crate.
- **Headless harness**: renders the same `Scene` without a window for snapshot
  tests (`SPEC.md` §13). `HeadlessHarness::snapshot` currently emits the
  deterministic JSON dump and leaves `png` as `None`.

## 9. Motion

- `maglev-motion` tracks active animations against the frame clock.
- Style transitions: per animated property, interpolate old -> new resolved
  value over `spec.duration` after `spec.delay` with the easing curve.
- Named keyframes (`KeyframesRegistry`): `animation` shorthand strings are
  parsed by `parse_animation` into `AnimationSpec` (name, duration, easing,
  iterations, delay) and sampled against registered stops.
- Presence: `PresenceState` keeps a removed subtree alive while its `exit`
  block animates, then detaches it.
- Layout animations: opt-in `animate_layout` records the previous rect and
  FLIP-interpolates position/size changes.
- Scroll physics: momentum decay via `decay_velocity`.

## 10. Platform (Windows 11)

- `maglev-platform` wraps winit for windowing and input, plus the `windows`
  crate for Win32/DWM features:
  - DWM system backdrops (`mica`, `acrylic`, `tabbed`) and solid fallback;
  - `decorations: false` windows: `WM_NCHITTEST` mapping for drag regions,
    Snap Layouts support, and window-control commands;
  - per-monitor DPI awareness and `ScaleFactorChanged`;
  - clipboard (text + image), file drag & drop, IME (`ImeEvent`), global
    hotkeys (`RegisterHotKey`), system dark-mode/accent detection.
- Events are normalized into `PlatformEvent`; the engine translates them into
  widget events (`WidgetEvent`) and window callbacks.
- **Stub:** only the value types, the clipboard trait, and the accelerator
  parser exist.

## 11. Widgets and event routing

- `maglev-widgets::Widget` is the public Rust extension point: `measure`,
  `paint`, `event`, `focusable`. Built-in primitives implement it (TODO(impl)).
- The primitive tree is a retained tree of `WidgetNode`s (`Primitive` = Box,
  Spacer, Text, Image, Icon, ScrollArea, TextInput, Overlay, DragRegion,
  WindowButtons).
- Event routing (TODO(impl)): hit-test topmost layer first -> bubble from target
  through ancestors -> window; focus follows click/ Tab; hover/press/focus
  states drive the state keys of §8.3.
- `FocusState` already tracks the focused node and `focus_visible`.
- Overlays live in separate layers but share the focus/event system; battery
  overlays (Tooltip, Popover, DropdownMenu, Dialog, ...) are Levitas components
  built on `ui.overlay`.

## 12. Levitas adapter (`crates/maglev`)

- Plugin entry generated by `levitas_plugin::export_module!` for module
  `maglev.core`. ABI v2 exports one module per library; `maglev.ui` is listed
  in `ui_module.rs` as the planned second native module and waits for
  `LEVITAS_CHANGES.md` §1.
- **Host value mapping** (pure Rust core, no Rust ownership in scripts):
  - `signal` -> `Rc` signal handle (implemented: `get`, `set`, `update`);
  - planned types: `derived`, `effect`, `window`, `widget`, `event`,
    `style_table`, `theme`, `token`, `keyframes`, `hotkey`, `channel_bridge`;
  - every handle validates its receiver on each call and returns a catchable
    `"host"` error for stale/destroyed/foreign handles.
- **Callbacks**: stored with `Context::callback` (weak, scope-owned) inside
  widget/host state; invoked with `Context::invoke`; results that are task
  values are started with `Context::task_spawn`.
- **run**: blocking native call; the engine loop drives the VM via the host
  event-loop hook once available.
- **Error policy**: `maglev-engine::ErrorPolicy` calls Levitas-registered
  observers (`core.set_error_hook`) with `ErrorInfo`, then the adapter prints
  the trace to stderr, tears down and exits nonzero (hard abort).
- **Panic safety**: the crate keeps `#![forbid(unsafe_code)]`; the SDK macro is
  the only FFI surface.
- **Keyword arguments**: export entries in `export_module!` list their
  parameter names (`api_state(initial)`, `api_run(win, root)`, ...); the ABI v2
  bridge binds positional arguments first, then keywords by name (Levitas
  `SPEC.md` §6.3). Host-value methods stay positional-only.
- **Working stub**: `core.state(initial)` returns a real `signal` host value
  with `get`/`set`/`update`. Every other export returns a clear scaffolding
  error (kind `"host"`) naming the SPEC section.

## 13. Levitas battery sources (`lv/`)

- `lv/maglev/component/` holds the pure-Levitas battery widgets (PascalCase,
  `SPEC.md` §10). Stubs document signatures and rest on `maglev.ui` primitives.
- Until `LEVITAS_CHANGES.md` §1 lands, these files are illustrative and are not
  executed by any test.
- `maglev-compiler` is a reserved crate with no behaviour yet.

## 14. Dependency policy

Pragmatic ecosystem use, declared only when implementation starts (stubs stay
dependency-free except `levitas-plugin`):

| Crate | Planned crates | Why |
|---|---|---|
| `maglev-platform` | `winit`, `windows` | window/event loop/input; Win32/DWM extras cannot be avoided on the Windows-first target |
| `maglev-layout` | `taffy` | battle-tested CSS flex/grid engine |
| `maglev-text` | `cosmic-text`, `swash`, `fontdb` | shaping, bidi, line breaking, glyph rasterization |
| `maglev-render` | `wgpu`, `bytemuck`, `pollster`, `image`, `resvg`/`usvg` | GPU device/swapchain, vertex casting, image decoding, SVG rasterization |
| others | none | own code |

Everything visible is Maglev's own: no existing GUI toolkit (egui/iced/Slint/...)
sits underneath; wgpu and winit are plumbing.

## 15. Testing architecture

- Per-crate unit tests cover pure logic implemented in the scaffolding phase
  and grow with implementation.
- `maglev-engine` tests show the intended three-step contract: reactive
  scheduler dirty -> engine tick flush -> frame invalidated.
- `maglev-render::HeadlessHarness` is the anchor for golden snapshot tests:
  deterministic scene -> JSON structure dump + PNG (PNG pending). Snapshot
  directories will live under `crates/<crate>/tests/snapshots/`.
- CI runs `fmt`, `clippy -D warnings`, `check`, `test` on `windows-latest` with a
  sibling Levitas checkout for the plugin crate's path dependency.

## 16. Stub versus working (scaffolding status)

| Area | Working now | Stubbed (`TODO(impl)`) |
|---|---|---|
| reactive | `Signal` storage/get/set/update, `batch` depth tracking, `Scheduler` flags | dependency tracking, derived cache, effect re-runs/cleanup, flush execution |
| style | `Color::parse_hex`, `StyleMap` merge + state keys, theme tables (`light`/`dark`), `define_theme`, token handles | property extraction, token resolution at paint, animations |
| layout | `Rect::contains`, tree storage | `from_style_map`, taffy pass, caching |
| text | `TextStyle` default, heuristic shaper, font registry bookkeeping | cosmic-text shaping, glyph rasterization, `load_font` decoding |
| render | scene model, deterministic JSON snapshot dump | wgpu pipelines, batching, layers/effects, PNG output |
| motion | keyframes registry, `parse_animation`, scroll velocity decay, presence enum | animation clock, sampling, FLIP, exit retention |
| platform | `WindowOptions` defaults, `Accelerator::parse`, value types | winit event loop, window creation, all Win32 integrations |
| widgets | `FocusState`, event-kind -> prop-name mapping, `Widget` trait signature | layout/paint/event impls, tree, hit-test, overlays |
| engine | dirty-flag hand-off, `ErrorPolicy` observer dispatch, `WindowModel` command queue | mount tree, dispatch loop, paint/run loop, panic teardown |
| adapter | `maglev.core.state` host value (`get`/`set`/`update`); keyword parameter names declared for all 10 `maglev.core` exports | every other export; `maglev.ui` registration; observers; panic abort |
| compiler | crate exists | everything |
