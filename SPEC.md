# Maglev Specification

Status: **draft 0.1 - scaffolding**. This document is the normative contract
for the Maglev GUI framework as designed in the scaffolding phase. Every
crate in this repository is currently a stub; `SPEC.md` describes the target
behaviour, and `ARCHITECTURE.md` describes how the crates are meant to get
there.

Normative words: **MUST**, **MUST NOT**, **SHOULD**, **MAY**.

Sections tagged **(pending Levitas)** depend on items in
`LEVITAS_CHANGES.md` and cannot run on today's Levitas.

---

## 1. Identity and scope

Maglev is a GUI framework for the Levitas language. It is:

- **A native Rust library delivered to Levitas as a dynamic plugin** (ABI v2,
  `maglev.dll`), imported as the package `maglev`.
- **Retained and fine-grained reactive**, in the spirit of Svelte 5: component
  functions run once, bindings subscribe to signals, updates patch only what
  changed, and a frame is rendered only when something changed.
- **Markup-free**: all UI is Levitas-native code (call-style constructors with
  keyword arguments). There is no template language and no `.mgv` file.
- **Headless primitives in Rust + batteries in Levitas**: `maglev.ui` exposes
  unstyled primitives; `maglev.component` composes them into prebuilt widgets
  (`Button`, `TextField`, `DataGrid`, ...) with minimal token-based defaults.
- **Windows 11 first**, single window, own 2D renderer on wgpu.

### 1.1 Design commitments

1. **Performance & footprint** - no webview, no browser, no continuous redraw.
2. **Distinctive look & feel** - total creative control over visuals; reference
   direction for default component styling is *modern minimal*
   (Linear/Raycast-like restraint).
3. **Ergonomic Levitas-first API** - snake_case functions, kwargs, observable
   thunks, signal bindings; nothing about Rust ownership leaks into script.
4. **Single-binary distribution** - `maglev.dll` + Levitas source package.
5. **Creative freedom** - "as free as the web": highly customizable look and
   behaviour (layers, blur, transforms on widgets and glyphs, animation, SVG).

### 1.2 Out of scope for 0.1

See §14 for the full deferred/out-of-scope list.

---

## 2. Package and import surface

```levitas
import maglev.core as core                 // native (Rust)
import maglev.ui as ui                     // native (Rust)
from maglev.component import Button        // Levitas source
```

- `import maglev` alone **exports nothing**; the package only provides the
  three submodules below.
- **`maglev.core`** (native): reactive runtime, window handle, `run`, error
  hook, hotkeys, channel bridge.
- **`maglev.ui`** (native): layout helpers and primitives, style tables,
  transitions, keyframes, themes, fonts, event object type.
- **`maglev.component`** (Levitas source): battery components. Ships as
  `.lv` files under `lv/maglev/component/` in this repository.

**(pending Levitas)** Today a dynamic plugin exports exactly one module whose
name is a single identifier. Multiple submodules (two native, one Levitas
source) in one package require the package-level library support described in
`LEVITAS_CHANGES.md` §1. All API below assumes that support.

**Native keyword arguments (landed in Levitas, plugin ABI v2).** Native
module functions accept keyword arguments when their module descriptor
declares parameter names; `maglev.core` declares them for all ten exports and
`maglev.ui` primitives will declare them the same way (Levitas
`export_module!`, `LEVITAS_CHANGES.md` §2). Every signature in §4-§9 lists its
parameter names in positional order; those names are the keyword names.
Host-value methods (`signal.get()`, `win.set_title("...")`, ...) remain
positional-only.

### 2.1 Naming

| Surface | Convention | Examples |
|---|---|---|
| `maglev.core` / `maglev.ui` functions, functions in `.lv` sources | snake_case | `state`, `derived`, `scroll_area`, `set_theme` |
| `maglev.component` battery components | PascalCase | `Button`, `TextField`, `DataGrid` |
| Props, style keys, map keys | snake_case | `on_click`, `background_color`, `min_size` |
| State keys | `:name` | `:hover`, `:focus_visible` |
| Host value types | lowercase | `signal`, `window`, `event`, `theme` |

---

## 3. Authoring model

- **No markup.** UI is Levitas code: functions returning widget trees.
- **Components are plain Levitas functions.** `function Counter(initial = 0) { ... }`
  returns a widget tree. There is no component keyword and no custom syntax.
- **Call-style constructors with keyword arguments**:
  `ui.box(style: s.root, children: [...])`, `Button("Save", on_click: save)`.
- **Single execution per mount (Svelte 5 model).** A component function body
  runs once when mounted. It is *not* re-run when state changes; reactivity is
  per prop (thunks, signals) and per binding.
- **UI is data.** Every `maglev.ui` constructor returns a widget handle (a host
  value of type `widget`) that describes a node and may carry imperative
  methods. Widgets are composed into trees by passing them as `children`.

---

## 4. Reactive runtime (`maglev.core`)

### 4.1 Signals - `state(initial) -> signal`

```levitas
from maglev.core import state

count = state(0)
count.get()            // -> 0
count.set(1)           // write
count.update(n => n + 1)   // -> 2, returns the new value
```

- Signals are **shallow**: the signal stores one value. Lists, maps and records
  are copy-on-write Levitas values; nested mutation is done by producing a new
  value and calling `set` (`items.set([...items.get(), new_item])`).
- `update(fn)` calls `fn(current)` and writes the result back.
- Signals are host values of type `"signal"`; identity equality, truthy,
  display `<signal>`.
- A signal is **isolate-local** (§4.10).

### 4.2 Derived - `derived(compute) -> derived`

```levitas
double = derived(() => count.get() * 2)
double.get()           // -> 4
```

- Auto-tracked, lazy, memoized. Reading `get()` records the signals read by
  `compute`; the value is recomputed only when one of them changed.
- Read-only host value of type `"derived"`.
- Errors raised by `compute` propagate to the reader.

### 4.3 Effects - `effect(run) -> effect`

```levitas
stop = effect(() => {
    print(f"count is {count.get()}")
    return () => print("cleanup")    // optional cleanup
})
stop.stop()
```

- Auto-tracked. Runs once immediately, then re-runs when a tracked dependency
  changes.
- `run` may return a cleanup function. Cleanup runs before each re-run and once
  when the effect is stopped/disposed.
- Effects **MUST be synchronous** (async handlers are allowed, async effects
  are not; spawn a task inside the effect instead).
- `.stop()` cancels the effect and runs pending cleanup; idempotent.

### 4.4 `untrack(compute)` and `batch(work)`

- `untrack(compute)` calls `compute` without subscribing the current tracking
  context to signals read inside; returns its result.
- `batch(work)` runs `work`, collects all signal writes inside it, and flushes
  once at the end; returns its result.

### 4.5 Flush model

- `sig.set(v)` updates the value **immediately**; readers of `get()` see the new
  value at once.
- Dependent bindings and effects are marked dirty and **batched**: they flush
  once at the end of the current event handler / effect / `batch(work)` call
  (Svelte-5-like).
- Flush order: (1) dirty effects run (cleanup, then body); (2) dirty reactive
  props/bindings are re-evaluated and patched; (3) style/layout/paint are
  invalidated if anything visible changed; (4) a frame is requested.
- No flush happens mid-callback. Multiple writes in one handler cause one flush
  and at most one frame.

### 4.6 Reactive props (auto-reactive thunks)

A prop value is classified by shape and prop name:

| Prop value | Meaning |
|---|---|
| plain value (string, number, list, map, widget, ...) | static, used as-is |
| **function** (arrow, lambda, function expression) on a non-callback prop | **reactive thunk**: evaluated in a tracked computation; re-evaluated and patched when tracked signals change |
| `signal` / `derived` on a read-only prop | read reactively (like a thunk) |
| `signal` on a **bindable** prop (`value` of `text_input` and battery fields) | **two-way binding** (§4.7) |
| function on a callback prop (`on_*`, `render`, ...) | event/behaviour callback, never tracked |
| function inside `children` | reactive snippet: re-evaluated in a tracked scope, must return widgets |

```levitas
ui.text(() => f"Count: {count.get()}")           // only this text patches on change
ui.box(style: () => {"opacity": open.get() and 1 or 0})
```

- A prop thunk that returns `none` for `children` contributes no widget.
- The **future compiler** (§5 of `LEVITAS_CHANGES.md`) may auto-wrap expressions
  into thunks; the runtime semantics stay exactly these.

### 4.7 Two-way binding

- Passing a `signal` as the `value` prop of `ui.text_input` (and of battery
  inputs) binds it two-way: the widget reads `signal.get()` and writes
  `signal.set(new_text)` when the user edits.
- Passing a thunk or plain string to `value` is one-way.
- One-way is always available explicitly:
  `value: () => name.get(), on_input: e => name.set(e.text)`.

### 4.8 Lifecycle

- `on_mount: fn` and `on_destroy: fn` are widget props on any widget,
  including the root passed to `run`.
- `on_mount` runs after the widget is attached to the mounted tree (children
  first, bottom-up). `on_destroy` runs when the widget is removed from the
  mounted tree, before it is dropped.
- Both are synchronous callbacks (spawn a task for async work).
- **Context (`provide`/`inject`) is deferred to the compiler** and is not part
  of the runtime API in 0.1 (§14). `maglev-reactive::context` is reserved for it.

### 4.9 Errors in reactive code

Errors thrown by a derived, effect, thunk, lifecycle hook or handler follow the
panic policy of §5.4 unless caught inside the script first.

### 4.10 Threading, isolates, channels

- The UI **belongs to the isolate that called `run`** and all callbacks execute
  on that isolate's thread.
- Signals, derived values, widgets, themes and window handles are
  **isolate-local**: they cannot be transferred to another isolate.
- Background work uses ordinary Levitas isolates/channels. Messages arrive on
  the UI isolate through `core.bridge_channel(channel, handler)`, which
  receives from the channel while the app runs and calls
  `handler(message)` on the UI isolate (write signals inside it). Returns a
  handle with `.stop()`.

---

## 5. App, window, run (`maglev.core`)

### 5.1 Window handle - `window(options) -> window`

```levitas
win = core.window({
    "title": "Maglev Counter",
    "size": [480, 320],
    "min_size": [320, 200],
    "decorations": true,
    "backdrop": "mica",
    "on_close_requested": e => dirty.get() == false,
    "on_resize": e => print(f"{e.width} x {e.height}"),
})
```

Options (all optional):

| Key | Type | Default | Meaning |
|---|---|---|---|
| `title` | string | `"Maglev"` | window title |
| `size` | `[w, h]` logical px | `[1024, 720]` | initial inner size |
| `min_size` / `max_size` | `[w, h]` or none | none | size limits |
| `resizable` | bool | `true` | resizable window |
| `decorations` | bool | `true` | native OS title bar; `false` = custom chrome via primitives (§6.7) |
| `transparent` | bool | `false` | transparent background |
| `backdrop` | `"none"` \| `"mica"` \| `"acrylic"` \| `"tabbed"` | `"none"` | Windows 11 DWM system backdrop (falls back to solid on unsupported systems) |
| `background_color` | color or token | theme `bg` | default background |
| `centered` | bool | `true` | center on primary monitor |
| `icon` | path string | none | window icon |
| `on_close_requested` | fn(event) -> any | none | vetoable close (§5.3) |
| `on_closed` | fn(event) | none | window destroyed |
| `on_focus` / `on_blur` | fn(event) | none | activation changes |
| `on_resize` | fn(event) | none | logical size changed |
| `on_scale_factor_changed` | fn(event) | none | per-monitor DPI change |

The window handle is **reactive and imperative** (host value of type
`"window"`):

- `set_title(text)`, `set_size(w, h)`, `set_min_size(w, h)`,
  `set_max_size(w, h)`, `set_resizable(flag)`, `set_decorations(flag)`,
  `set_backdrop(name)`, `set_background_color(color)` - apply immediately if
  the window exists, otherwise stored and applied at `run`.
- `close()`, `minimize()`, `maximize()`, `toggle_maximize()`,
  `set_fullscreen(flag)`, `focus()`.

### 5.2 `run(win, root) -> map`

- Blocking call: creates the window from `win`, mounts `root` as the content
  tree, pumps the Windows message loop and the VM event-loop hook
  (`LEVITAS_CHANGES.md` §3), and returns after the window closes:
  `{"code": 0}`.
- Exactly one window per run in 0.1 (single-window model).
- `run` never returns on a panic-policy abort (§5.4): the process exits nonzero.

### 5.3 Close semantics

1. User clicks the close button / Alt+F4 / `WM_CLOSE`: `on_close_requested(e)`
   runs. If it returns exactly `false`, the close is **vetoed** and the window
   stays open. Any other return value (including `none`) allows the close.
2. `win.close()` closes unconditionally (no veto).
3. After the window is destroyed, `on_closed` runs, the reactive runtime is
   disposed (`on_destroy` hooks run), `run` returns and the script continues.

### 5.4 Runtime errors - panic policy

Uncaught runtime errors are **not warnings**. The policy is panic-like:

1. **Compile-catchable errors should not exist at runtime.** Once Levitas is
   statically typed/compile-resolvable, heavy errors (bad prop names, bad style
   keys, wrong arity, missing required props) MUST be compile errors
   (`LEVITAS_CHANGES.md` §5).
2. **Anything that still escapes at runtime is fatal.** When an error escapes
   an event handler, effect, thunk, derived, lifecycle hook or async task
   spawned by the engine:
   1. registered error observer hooks (`set_error_hook(hook)`) are called with an
      error info map `{"kind": string, "message": string, "origin": string}`
      (`origin` in `"event"` | `"effect"` | `"thunk"` | `"derived"` |
      `"mount"` | `"destroy"` | `"task"` | `"render"`); hooks are **observers
      only** and cannot suppress the abort;
   2. the message and trace are printed to stderr;
   3. the window is torn down immediately and the process exits nonzero.
3. Errors caught inside the script with `try`/`catch` before crossing a
   framework boundary are ordinary Levitas errors and are fine.

```levitas
core.set_error_hook(info => log_to_file(f"{info.kind}: {info.message}"))
```

### 5.5 Global hotkeys - `register_hotkey(accelerator, handler) -> hotkey`

- Registers a system-wide hotkey such as `"Ctrl+Shift+Space"`
  (modifiers: `Ctrl`, `Shift`, `Alt`, `Super`; Windows 11).
- `handler()` runs on the UI isolate. Returns a handle with `.unregister()`.

---

## 6. UI primitives (`maglev.ui`)

All constructors return a `widget` host value. Common props accepted by every
widget: `style` (§8), event props (§7), `on_mount`, `on_destroy`, `key`
(identity for keyed children and layout animations), `animate_layout` (§9.4).

### 6.1 Layout helpers

| Constructor | Description |
|---|---|
| `box(children: [...], style: ...)` | general container: CSS box model (flex, grid, block, absolute); the only layout primitive |
| `spacer(style: ...)` | empty flexible box (default `flex_grow: 1`) |
| `row(children: [...], gap: 0, align: "stretch", justify: "start", style: ...)` | flex row; lowers to `box` with `display: flex, flex_direction: row` |
| `col(children: [...], gap: 0, align: "stretch", justify: "start", style: ...)` | flex column |
| `stack(children: [...], style: ...)` | layered container: children overlap in the same cell (z-layering) |

`children` accepts widgets, `none` (skipped), nested lists, and thunks
returning any of those (reactive snippets).

### 6.2 `text(content, style: none, selectable: false, wrap: "word", max_lines: none, ...)`

- `content`: string or reactive thunk returning string.
- Styled by typography style keys (`color`, `font_family`, `font_size`,
  `font_weight`, `font_style`, `line_height`, `letter_spacing`,
  `text_align`, `text_overflow`).
- `selectable: true` enables text selection (read-only).
- `wrap`: `"word"` (default) | `"none"` | `"anywhere"`; `max_lines` with
  ellipsis when exceeded.

### 6.3 `image(src, fit: "cover", style: ...)` and `icon(svg, size: 16, tint: none, style: ...)`

- `image`: `src` is a project-root-relative path to PNG, JPEG, WebP, GIF or
  SVG. `fit`: `"cover"` | `"contain"` | `"fill"` | `"none"`.
- `icon`: SVG only - `svg` is SVG markup or a path to a `.svg` file;
  `tint` recolors a monochrome icon (color or token). **No bundled icon set**;
  icons come from user SVG files/markup.

### 6.4 `scroll_area(children: [...], direction: "vertical", style: ..., on_scroll: ...)`

- `direction`: `"vertical"` | `"horizontal"` | `"both"`.
- Scrollbars follow the active theme; momentum/smooth scrolling follows the
  scroll physics defaults (§9.5).
- Methods: `scroll_to(offset)`, `scroll_by(delta)`, plus per-axis variants.
- Virtualization is **deferred** (§14): the primitive renders all children.

### 6.5 `text_input(value: none, placeholder: "", multiline: false, read_only: false, disabled: false, max_length: none, style: ..., on_input: ..., on_submit: ..., on_change: ..., on_focus: ..., on_blur: ...)`

- The text editing core (IME, selection, clipboard, caret, undo/redo).
- `value`: string, thunk (one-way) or **signal** (two-way binding, §4.7).
- `on_input(e)` fires on every edit with `e.text`; `on_submit(e)` on
  Enter (single-line; Ctrl+Enter in multiline); `on_change(e)` on commit/blur.
- Methods: `focus()`, `blur()`, `select_all()`.

### 6.6 `overlay(open, children: [...], anchor: none, placement: "bottom_start", offset: [0, 0], dismiss_on_outside_click: true, trap_focus: false, on_dismiss: none, style: ...)`

- Hosts content in a layer above the normal tree, anchored to the sibling
  widget passed as `anchor` or positioned in window coordinates when `anchor`
  is `none`.
- `placement`: `"top_start"` | `"top"` | `"top_end"` | `"bottom_start"` |
  `"bottom"` | `"bottom_end"` | `"left_start"` | `"left"` | `"right_start"` |
  `"right"` | `"center"`. Flips automatically to stay inside the window.
- `open`: bool/thunk; closing animates presence `exit` styles before detaching.
- `on_dismiss` fires on outside click or Escape when dismissal is enabled.
- Foundation for the battery overlays (Tooltip, Popover, DropdownMenu, Dialog).

### 6.7 Custom window chrome - `drag_region(...)` and `window_buttons(...)`

- For `decorations: false` windows: `drag_region(children: [...], style: ...)`
  marks its area as a window drag region (double-click maximizes, Windows Snap
  layouts work); `window_buttons(style: ...)` renders minimize / maximize /
  close buttons wired to the window.
- No prebuilt `TitleBar` component in 0.1: users compose these primitives.

### 6.8 Widget handles

- Handles carry imperative methods where it matters (`input.focus()`,
  `area.scroll_to(y)`, `win.close()`) in addition to declarative props.
- Calling an imperative method before mount is a no-op or queued; after
  destroy it raises a catchable `"host"` error.

---

## 7. Events

### 7.1 Model (Svelte 5 conventions)

- Events are **props named `on_*`**: `on_click: e => ...`.
- Handlers receive an **event object** (host value of type `"event"`).
- Events **bubble**: widget -> ancestors -> window, unless stopped. The event
  object exposes `target` (widget that originated it), `current_target`
  (widget whose handler runs) and `kind`.
- `e.stop_propagation()` stops bubbling; `e.prevent_default()` cancels the
  default action (e.g. text input handling, Escape-dismiss, scroll).
- Returning `false` from a handler does **not** stop propagation. Only
  `on_close_requested` uses `false` as a veto (§5.3).
- **Async handlers are allowed**: if a handler is an async function, calling it
  returns a task; the engine starts it (`task_spawn`). The result is ignored;
  an error escaping the task triggers the panic policy.
- **Global shortcut registry is deferred** (§14): keyboard events are observed
  raw through `on_key_down` / `on_key_up`.

### 7.2 Event object

Common fields: `kind` (string), `target`, `current_target`, `modifiers`
(with `ctrl`, `shift`, `alt`, `meta` bools, also readable as `e.ctrl`,
`e.shift`, `e.alt`, `e.meta`).

| Kind | Extra fields |
|---|---|
| pointer (`click`, `double_click`, `pointer_down`, `pointer_up`, `pointer_move`, `pointer_enter`, `pointer_leave`, `context_menu`) | `x`, `y` (local logical px), `window_x`, `window_y`, `button` (for click/down/up/context_menu: `"left"` \| `"right"` \| `"middle"` \| `"back"` \| `"forward"`), `buttons` (list of buttons currently held) |
| `wheel` | `delta_x`, `delta_y` (logical px, already scaled by OS line settings) |
| `key_down`, `key_up` | `key` (logical key, e.g. `"a"`, `"Enter"`, `"F5"`), `code` (physical), `text` (for key_down when printable), `repeat` |
| `input`, `change`, `submit` | `text` |
| `scroll` | `x`, `y` (current offset) |
| `resize` | `width`, `height` (logical) |
| `focus`, `blur`, `close_requested`, `closed`, `mount`, `destroy`, `dismiss` | no extra fields |
| `drop` | `files` (list of paths), `text` (optional), `x`, `y` |

Methods: `stop_propagation()`, `prevent_default()`.

### 7.3 Event props

`on_click`, `on_double_click`, `on_pointer_down`, `on_pointer_up`,
`on_pointer_move`, `on_pointer_enter`, `on_pointer_leave`, `on_wheel`,
`on_key_down`, `on_key_up`, `on_input`, `on_change`, `on_submit`, `on_focus`,
`on_blur`, `on_context_menu`, `on_drop`, `on_scroll`, `on_resize`,
`on_mount`, `on_destroy`.

Window-level events live in the `window` options (§5.1).

---

## 8. Styling and themes (`maglev.ui`)

### 8.1 Style maps

A style map is a Levitas map with **snake_case CSS keys** and values:

- numbers = logical px (device-independent; scaled by monitor DPI),
- strings for keywords/units (`"auto"`, `"50%"`, color strings),
- colors (`"#rrggbb"`, `"#rrggbbaa"`, `"rgb(...)"`, `"rgba(...)"`),
- **live token handles** (`ui.light.accent`, §8.7),
- `ui.transition(value, spec)` wrapped values (§9.1),
- nested maps for state keys, `enter`, `exit`.

```levitas
"card": {
    "display": "flex",
    "flex_direction": "column",
    "padding": 16,
    "gap": 8,
    "background_color": ui.light.surface,
    "border_color": ui.light.border,
    "border_width": 1,
    "border_radius": ui.light.radius_md,
    ":hover": {"background_color": ui.light.surface_raised},
    ":focus_visible": {"border_color": ui.light.focus_ring},
}
```

### 8.2 Style tables and `style:`

```levitas
styles = ui.style({
    "root": {"display": "flex", "flex_direction": "column", "padding": 24},
    "title": {"font_size": 20, "font_weight": 600},
})

ui.box(style: styles.root, children: [ui.text("Hi", style: styles.title)])
ui.box(style: {"padding": 8})        // inline style map
ui.box(style: [styles.root, {"padding": 8}])   // merged left -> right
```

- `ui.style(map)` returns a `style_table` host value whose properties are the
  named style maps (`styles.root`).
- `style:` accepts one style map, a table entry, or a list; later entries
  override earlier ones. State keys / `enter` / `exit` merge recursively.
- **No utility-class strings** (the earlier Tailwind-like idea was dropped).

### 8.3 State keys

`:hover`, `:active`, `:focus`, `:focus_visible`, `:disabled`,
`:checked`, `:selected`, `:dragging`, `:open`.

State keys apply while the widget is in that state. `:focus` applies whenever
the widget has keyboard focus; `:focus_visible` applies only when focus came
from keyboard navigation. `focus_visible` is the conventional place for focus
rings.

### 8.4 Supported properties (initial set)

- **Layout**: `display` (`flex` | `grid` | `block` | `none`), `position`
  (`relative` | `absolute`), `top`, `right`, `bottom`, `left`, `width`,
  `height`, `min_width`, `min_height`, `max_width`, `max_height`,
  `flex_direction`, `flex_wrap`, `justify_content`, `align_items`,
  `align_self`, `align_content`, `flex_grow`, `flex_shrink`, `flex_basis`,
  `gap`, `row_gap`, `column_gap`, `grid_template_columns`,
  `grid_template_rows`, `grid_column`, `grid_row`, `overflow_x`,
  `overflow_y`, `z_index`.
- **Spacing**: `padding`, `padding_x`, `padding_y`, `padding_top`,
  `padding_right`, `padding_bottom`, `padding_left`, and the matching
  `margin*` keys.
- **Visual box**: `background_color`, `background` (color or
  `linear-gradient(...)` / `radial-gradient(...)` string),
  `border_color`, `border_width`, `border_top_*`, `border_right_*`,
  `border_bottom_*`, `border_left_*`, `border_radius`,
  `border_top_left_radius`, `border_top_right_radius`,
  `border_bottom_left_radius`, `border_bottom_right_radius`,
  `box_shadow` (e.g. `"0 4 12 0 rgba(0,0,0,0.25)"`), `opacity`.
- **Typography**: `color`, `font_family`, `font_size`, `font_weight`,
  `font_style`, `line_height`, `letter_spacing`, `text_align`,
  `text_overflow`, `white_space`, `user_select`.
- **Effects**: `transform` (`translate`/`scale`/`rotate`/`skew` strings),
  `filter` (`blur(...)`), `backdrop_filter` (`blur(...)`), `mix_blend_mode`,
  `cursor`, `visibility`.
- **Animation**: `animation` (§9.2); `enter` / `exit` blocks (§9.3).

Unknown keys are compile errors once Levitas is static (and raise a catchable
`"value"` error at runtime before then).

### 8.5 Transitions - `transition(value, spec)`

```levitas
// examples of transition-wrapped property values
"opacity": ui.transition(1, {"duration": 180, "easing": "ease_out"})
"background_color": ui.transition(ui.light.accent, {"duration": 120})
"opacity": ui.transition(() => open.get() and 1 or 0, {"duration": 150})
```

- Wraps a style value (plain, token, or thunk) with a transition: when the
  resolved value changes (state change, signal change, token change), the
  rendered value animates from the old value to the new one.
- `spec`: `duration` (ms, default `150`), `delay` (ms, default `0`), `easing`
  (`"linear"` | `"ease"` | `"ease_in"` | `"ease_out"` | `"ease_in_out"` | a
  `ui.cubic_bezier(x1, y1, x2, y2)` value; default `"ease"`).
- Multiple writes within one flush collapse to one animation from the
  currently rendered value.

### 8.6 `ui.cubic_bezier(x1, y1, x2, y2)`

Returns a custom easing value usable wherever `easing` is accepted.

### 8.7 Themes and tokens

**Roles.** A theme is a table of named tokens in three groups:

- **Colors** (13 roles): `bg`, `surface`, `surface_raised`, `text`,
  `text_muted`, `accent`, `accent_text`, `border`, `border_strong`,
  `danger`, `warning`, `success`, `focus_ring`.
- **Radii** (px): `radius_sm` 4, `radius_md` 8, `radius_lg` 12,
  `radius_full` 9999.
- **Spacing** (px): `space_1` 4, `space_2` 8, `space_3` 12, `space_4` 16,
  `space_6` 24, `space_8` 32.
- **Typography**: `font_family`, `font_size_sm` 12, `font_size_md` 14,
  `font_size_lg` 16, `font_size_xl` 20, `font_size_2xl` 24,
  `font_weight_normal` 400, `font_weight_medium` 500,
  `font_weight_semibold` 600, `font_weight_bold` 700, `line_height_tight`
  1.25, `line_height_normal` 1.5.

Shadows and motion durations are **not** theme tokens in 0.1.

**Built-in themes.** `ui.light` and `ui.dark` are ready-made themes (neutral
minimal palette, system UI font family).

**Live token handles.** Property access on any theme handle returns a **live
role handle**, not a snapshot value:

```levitas
"background_color": ui.light.surface   // live role handle for "surface"
ui.light.value("surface")              // plain snapshot value (for non-style use)
```

A live handle names only the *role*. It is resolved through the **active
theme** at paint time, so static style tables built at module load keep
working after a theme swap - no style rebuild is needed.

**Switching and custom themes.**

```levitas
my = ui.define_theme({"accent": "#0ea5e9"}, base: ui.dark)  // overrides on a base
ui.set_theme(my)        // global swap; repaints every token-styled widget
ui.set_theme(ui.light)
ui.active_theme()       // current Theme handle
```

- Theme scope is **global** in 0.1 (no per-subtree theme prop).
- `define_theme(overrides, base: ui.light)` fills unspecified roles from
  `base`.

### 8.8 Fonts - `load_font(path) -> family`

- Default family is the Windows system UI font
  (`"Segoe UI Variable Text"`, falling back to `"Segoe UI"`).
- `ui.load_font(path)` loads a `.ttf`/`.otf`/collection from a project-relative
  path and returns the family name usable in `font_family` and themes.
- `ui.light.font_family` is the default typography token.

---

## 9. Motion

### 9.1 Property transitions

See §8.5. Transitions are declared **only** with `ui.transition()` wrappers on
style values; there is no CSS `transition` string key.

### 9.2 Keyframes

```levitas
ui.keyframes("spin", {
    "from": {"transform": "rotate(0deg)"},
    "to":   {"transform": "rotate(360deg)"},
})

ui.icon(svg: logo, style: {"animation": "spin 800ms linear infinite"})
```

- `ui.keyframes(name, frames)` registers a **global named** keyframe track
  (offsets `"from"`, `"to"`, or percentages like `"50%"`). Re-registering a
  name replaces it.
- `animation` shorthand: `"<name> <duration>[ms|s] <easing> <iterations> [delay]"`
  where iterations is a number or `"infinite"` (e.g. `"spin 800ms linear infinite"`).
  Defaults: duration 300ms, easing `ease`, iterations 1.
- Longhand keys are also accepted: `animation_name`, `animation_duration`,
  `animation_easing`, `animation_iterations`, `animation_delay`.

### 9.3 Presence (enter/exit)

Widgets that mount/unmount (conditional children, overlays) animate
automatically using `enter` and `exit` blocks in their style map:

```levitas
"toast": {
    "opacity": ui.transition(1, {"duration": 150}),
    "transform": ui.transition("translate_y(0)", {"duration": 150}),
    "enter": {"opacity": 0, "transform": "translate_y(8)"},
    "exit":  {"opacity": 0, "transform": "translate_y(8)"},
}
```

- On mount the widget starts from the `enter` overrides and animates to its
  normal values using each property's transition spec.
- On removal the widget is kept rendered while it animates to the `exit`
  overrides, then detached and destroyed (`on_destroy` runs after the exit
  completes).
- Without `enter`/`exit` blocks, mount/unmount is instant.

### 9.4 Layout animations - `animate_layout`

```levitas
ui.box(animate_layout: {"duration": 200, "easing": "ease_out"}, children: [...])
```

- Opt-in per widget: when its laid-out rect changes (size or position), Maglev
  interpolates from the previous rect to the new rect (FLIP-style) over
  `duration` ms. Default `easing` is `ease_out`.
- Keyed list children (`key: ...`) with `animate_layout` animate moves when
  reordered.

### 9.5 Scroll physics

Inertial scrolling is on by default (wheel/trackpad momentum decays smoothly);
`scroll_area` exposes the standard Windows feel. Overscroll rubber-banding is
off by default on Windows.

### 9.6 Frame scheduling

- **On-demand invalidation only.** No continuous vsync redraw loop.
- A frame is requested when a flush changes styles/layout/paint; animations
  keep requesting frames until they settle. An idle window does no work.

---

## 10. Components (`maglev.component`)

- Shipped as pure Levitas source (`lv/maglev/component/*.lv`), PascalCase
  names, call-style kwargs.
- **Minimal token-based defaults**: every component is presentable without
  any `style:`, using roles from the active theme; every visual part can be
  overridden with `style:` (inline map or merged list) and state keys.
- Built entirely on `maglev.ui` primitives; no Rust code behind them.

### 10.1 Catalog (first version)

| Family | Components |
|---|---|
| Basic controls | `Button`, `IconButton`, `Switch`, `Checkbox`, `Radio`, `RadioGroup`, `Slider` |
| Text fields | `TextField`, `TextArea`, `NumberField`, `SearchField`, `PasswordField` |
| Selection | `Select`, `Combobox` |
| Disclosure & popovers | `Accordion`, `Collapsible`, `Tooltip`, `Popover`, `HoverCard` |
| Overlays & menus | `Dialog`, `Drawer`, `Toast` (+ toast stack helper), `DropdownMenu`, `ContextMenu` |
| Data | `List`, `DataGrid` (sorting, selection, column sizing), `Tree` |
| Display & feedback | `Card`, `Badge`, `Avatar`, `Tag`, `Skeleton`, `Spinner`, `Progress`, `Separator` |
| Rich display | `Markdown`, `CodeBlock` (syntax-highlighted display; not an editor) |

Illustrative signatures:

```levitas
Button("Save", on_click: save, disabled: false, style: none)
TextField(value: name, placeholder: "Your name", on_change: commit)
Select(options: ["A", "B"], value: pick, on_change: e => pick.set(e.value))
Dialog(open: shown, title: "Delete file?", children: [...], on_dismiss: close)
DataGrid(rows: rows, columns: [...], on_select: ...)
Toast(message: "Saved", open: saved, duration: 3000)
```

### 10.2 Not in the first catalog

Navigation widgets (`Tabs`, `Breadcrumb`, `Sidebar`, `Toolbar`), command palette,
date/time pickers, color picker, form helper layer, prebuilt `TitleBar`,
bundled icon set, charts, webview, code editor, terminal, media players, maps.

---

## 11. Rust extension API

- `maglev-widgets` exposes the public **`Widget` trait** (implemented by all
  built-in primitives, usable by third parties):

```rust
pub trait Widget {
    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, constraints: Size) -> Size;
    fn paint(&mut self, ctx: &mut PaintCtx<'_>, bounds: Rect);
    fn event(&mut self, ctx: &mut EventCtx<'_>, event: &WidgetEvent) -> EventResult;
    fn focusable(&self) -> bool;
}
```

- Third-party native widgets are distributed as additional Rust crates and
  registered on the engine before `run` (packaging as separate Levitas plugins
  is planned; the trait shape is stable enough to build on now).
- The engine crates are pure Rust and never depend on Levitas; only the
  `maglev` plugin crate adapts host values, callbacks and modules.

---

## 12. Levitas integration

- **Blocking `run`**: `core.run` owns the isolate thread and pumps Windows
  messages; the VM's task scheduler is kept alive through the host event-loop
  hook (`LEVITAS_CHANGES.md` §3).
- **Handles**: widget/window/signal/theme/event handles are host values of
  type `"host"`; all are isolate-local. There is no Rust lifetime or borrow
  visible to scripts - copy any handle freely (identity equality).
- **Callbacks**: stored as scope-owned weak `Callback`s; the engine keeps
  widget trees and reactive nodes alive, not the other way round.
- **Async**: handlers may be async functions; the adapter starts the returned
  task with `task_spawn`.

---

## 13. Testing and verification

- **Unit tests** per crate for the pure logic of that crate (reactivity graph,
  style merge, layout, text measurement, event routing, motion curves, ...).
- **Headless snapshot harness** (`maglev-render::HeadlessHarness`):
  - renders scenes without a window (headless wgpu adapter / software
    fallback), deterministic by contract: fixed clock, DPI 1.0, fixed font set;
  - produces a **golden PNG** (pixel comparison with tolerance) **and** a
    **structural JSON dump** (widget tree, layout rects, resolved styles,
    visibility);
  - golden files live under `tests/snapshots/` next to the fixtures.
- **CI**: GitHub Actions on `windows-latest` (`fmt --check`, `clippy -D
  warnings`, `check`, `test`).

---

## 14. Deferred and out of scope (0.1)

- Compiler runes (`state` / `derived` / `effect` sugar), auto-wrapped
  components, scoped `provide`/`inject` context (deferred to `maglev-compiler`
  when Levitas grows a compiler hook).
- Hot reload (only identity/state hooks are designed for; no HMR machinery).
- Multi-window apps (single window per run).
- Tray icon, native file dialogs, OS notifications, taskbar extras.
- Virtualized lists/tables (no virtual-list primitive; `scroll_area` renders
  all children).
- First-class canvas / arbitrary vector path API for scripts (only SVG icons
  and images); standalone tween/spring primitives; keyframe shorthand
  extensions beyond §9.2.
- Global shortcut registry / accelerator system (raw key events only).
- Per-subtree theme scoping; shadow/motion theme tokens.
- Tailwind-like utility class strings; CSS stylesheet text parsing.
- Bundled icon set; navigation/date/color widgets; form helpers; charts;
  webview; code editor; terminal.
- Linux/macOS support (architecture stays portable; Windows 11 is the only
  target).
- UI state shared across isolates (channel bridge helper only).

---

## 15. Glossary

| Term | Meaning |
|---|---|
| **Signal** | Shallow reactive value (`core.state`). |
| **Derived** | Lazy, memoized, auto-tracked read-only value (`core.derived`). |
| **Effect** | Auto-tracked side-effect computation with optional cleanup (`core.effect`). |
| **Thunk** | Plain function passed as a prop value, evaluated reactively (§4.6). |
| **Binding** | A per-prop tracked computation the engine patches when dependencies change. |
| **Flush** | Batched pass that runs dirty effects and patches dirty bindings. |
| **Primitive** | Rust-implemented widget from `maglev.ui` (unstyled). |
| **Battery** | Prebuilt component from `maglev.component` with token-based defaults. |
| **Style map** | Levitas map of snake_case CSS keys to values (§8.1). |
| **Style table** | Named collection of style maps returned by `ui.style` (§8.2). |
| **Live token handle** | Role reference such as `ui.light.accent` resolved via the active theme at paint (§8.7). |
| **Presence** | Enter/exit animation for mount/unmount via `enter` / `exit` blocks (§9.3). |
| **Panic policy** | Hard-abort behaviour for uncaught runtime errors (§5.4). |
