# Levitas changes required by Maglev (memo)

Maglev is built as a Levitas plugin (ABI v1) plus Levitas source components.
The current Levitas tree already provides almost everything needed: the plugin
SDK (`levitas-plugin`), host values with methods/properties, stored
`Callback`s, async host operations, `task_spawn`, and `std.channel` /
`std.isolate`. The items below are the gaps Maglev's design depends on.

Nothing here is implemented in Maglev; this file is the hand-off list for the
Levitas-side work that must land before real Maglev implementation starts.

---

## 1. Mixed Rust + Levitas libraries (package with submodules)

**Needed by:** every Maglev import; the split between native primitives and
Levitas batteries.

Today a dynamic plugin is a single shared library exporting a single module
whose name is one identifier (`import levitate` -> `src/levitate.dll`).
Maglev must be one package that resolves three submodules:

```levitas
import maglev.core as core        // native, Rust
import maglev.ui as ui            // native, Rust
from maglev.component import Button   // Levitas source
```

`import maglev` alone must export nothing.

Requirements:

- A package `maglev` may contain native modules (`maglev.core`, `maglev.ui`)
  and Levitas-source modules (`maglev.component`), resolved as one library.
- One `maglev.dll` (cdylib built from the `maglev` crate) must be able to back
  more than one native module. Either the plugin ABI gains a multi-module
  export (e.g. the entry reports a list of module descriptors instead of one
  `export_module!`), or the loader accepts a package directory mapping
  module names to libraries. `maglev.ui` is scaffolded as a native
  `NativeModule` descriptor but cannot be registered until this exists.
- `maglev.component` contains Levitas files and must support
  `from maglev.component import Button, TextField`. Current Levitas has no
  re-export syntax (`SPEC.md` §9.1); the package format needs module
  aggregation for a submodule backed by several `.lv` files (planned repo
  layout: `lv/maglev/component/*.lv`).
- Resolution rules for dotted imports of plugin-provided modules need to be
  specified (they are currently absent: native modules support dots only for
  embedded registration, not for dynamic plugins).

**Fallback if only one native module ever fits in a DLL:** ship two plugin
libraries (`maglev`, `maglev_ui`) plus the `.lv` sources; the public import
surface stays `maglev.core` / `maglev.ui` / `maglev.component`.

## 2. Keyword arguments for native functions

**Needed by:** every `maglev.ui` primitive and `maglev.core` function call.

The chosen API style is call-style constructors with keyword arguments:

```levitas
ui.box(style: styles.root, children: [
    ui.text("Hello", selectable: true),
])
core.state(0)
```

Current Levitas (`SPEC.md` §6.3): native module functions and host-value
methods are positional-only; keyword arguments raise
`native function MODULE.NAME() does not accept keyword arguments`.

Requested: native module functions (at minimum) accept keyword arguments
matched against parameter names declared in the module descriptor, with the
same binding rules as user functions (positional first, then keywords, arity
checked by the bridge). If host-value methods can join, `win.set_title(text: "x")`
would work too, but that is optional - Maglev calls methods positionally.

Until this lands, every Maglev example in `SPEC.md` is the target syntax only.

## 3. Host event loop hook

**Needed by:** async event handlers, timers, channel messages, animations
driven by tasks while the window is open.

`maglev.core.run(win, root)` is a blocking native call (the chosen entry
style). It pumps the Windows message loop on the isolate thread. While it is
blocked inside the native call, the VM is not running, so tasks started with
`HostContext::task_spawn` (async handlers, `std.time.sleep`, channel
receivers, `core.bridge_channel` workers) cannot make progress.

Requested: a dedicated host event-loop integration - an API through which a
plugin that owns the isolate thread's main loop lets Levitas keep scheduling
its ready queue (tasks, wakers, timers) between native loop iterations, and
gets a wake-up when new tasks become ready. A re-entrant
`pump_tasks(budget)`-style call is the minimal shape; a full host-loop hook
(callback-based run loop driven by Levitas, similar to winit's
`run_app_on_demand`) is the cleaner one. Either way, async handlers must be
able to complete while `run` blocks, and their state writes must be visible
to the reactive flush on the same isolate.

## 4. Structured error information across the host boundary

**Needed by:** the observer error hook (`core.set_error_hook`) and the
panic-style report.

`HostError` carries `kind` + `message` only. For the error hook and the
stderr report Maglev wants source location (file, line, column) and, when
available, a Levitas call stack for errors raised by script callbacks invoked
from native code (`Context::invoke` / `Context::call`). If Levitas prefers,
an opaque error value or a host-callable `format_error(err)` would do.

## 5. Future static / compile-resolvable programming model

**Needed by:** `maglev-compiler` (reserved crate) and the runes/scoped APIs
that were deliberately deferred from the runtime surface.

When Levitas becomes statically typed and compile-resolvable, Maglev wants to
layer:

- **Runes**: `count = state(0)` then `count` / `count += 1` rewritten to
  `Signal::get/set`; `derived(expr)`, `effect { ... }` - compiler sugar over
  the runtime API in `maglev.core`.
- **Auto-wrapped components**: plain `function Counter(...)` bodies get
  component instances on the call stack, enabling scoped
  `on_mount`/`on_destroy`/`provide`/`inject` (the runtime currently only
  has `on_mount` / `on_destroy` widget props and no context API).
- **Auto-reactive bindings**: `ui.text("Count: {count}")`-style expressions
  rewritten to reactive thunks; `value: bind(name)` for two-way binding (the
  runtime accepts a Signal in `value` already).
- **Compile-time heavy errors**: errors detectable statically (bad prop names,
  bad style keys, wrong arity) become compile errors instead of runtime panics.

Requested from Levitas: a compiler extension point - macro/hook/lint API -
that `maglev-compiler` can target. The crate is deliberately a placeholder
until Levitas picks the mechanism.

## Not requested

- No changes to host values, `Callback`, `task_spawn`, `std.channel` or
  `std.isolate` are needed for the runtime core.
- No change to `std.fs` is needed: Maglev reads image/SVG/font files itself
  through Rust (project-root relative), not through Levitas.
