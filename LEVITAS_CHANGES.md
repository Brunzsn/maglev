# Levitas changes required by Maglev (memo)

Maglev is built as a Levitas plugin (plugin ABI **v2**) plus Levitas source
components. The Levitas tree already provides most of what Maglev needs: the
plugin SDK (`levitas-plugin`), host values with methods/properties, stored
`Callback`s, async host operations, `task_spawn`, `std.channel` /
`std.isolate`, and - since Levitas commit `243f7d9` - **keyword arguments for
native module functions**. The items below are the remaining gaps Maglev's
design depends on.

Nothing here is implemented in Maglev; this file is the hand-off list for the
Levitas-side work that must land before real Maglev implementation starts.

## Status

| # | Item | Status |
|---|---|---|
| 1 | Mixed Rust + Levitas libraries (package with submodules) | **open** - blocks real implementation |
| 2 | Keyword arguments for native functions | **landed** in Levitas `243f7d9` (`feat(native): support keyword arguments`, ABI v2) |
| 3 | Host event loop hook | **open** |
| 4 | Structured error information across the host boundary | **open** |
| 5 | Future static / compile-resolvable programming model | **open** (future; compiler crate reserved) |

---

## 1. Mixed Rust + Levitas libraries (package with submodules)

**Status: open.** Needed by every Maglev import; the split between native
primitives and Levitas batteries.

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
  module names to libraries. `maglev.ui` is scaffolded as a native module
  manifest (`crates/maglev/src/ui_module.rs`) but cannot be registered until
  this exists.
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

## 2. Keyword arguments for native functions - LANDED

**Status: landed** in Levitas commit `243f7d9` (`feat(native): support keyword
arguments`), which bumps the dynamic plugin ABI to **v2**
(`lv_plugin_entry_v2`).

How Levitas now behaves (`SPEC.md` §6.3, §10.6, §10.8):

- An export entry in `export_module!` may list parameter names in parentheses
  after the function identifier, in positional order:
  `"state" => arity::exact(1) => api_state(initial)`.
- A declared parameter list requires a bounded arity whose maximum equals the
  parameter count; the arity minimum is the required prefix. Optional
  parameters have no default expressions; an omitted optional parameter
  before a supplied later one arrives as `none`, and trailing omitted
  optionals are absent from the argument slice.
- Callers may then pass positional arguments first and keyword arguments by
  name in any order (`state(initial: 0)`, `run(win: w, root: tree)`).
  Unknown names, duplicate bindings and missing required parameters raise
  `"arity"` errors from the bridge.
- Exports without a parameter list stay positional-only; **host-value methods
  remain positional-only** (`win.set_title("x")` - Maglev already calls
  methods positionally, so no change is needed there).

What Maglev did with it:

- `crates/maglev/src/lib.rs` declares parameter names for all ten
  `maglev.core` exports (`state(initial)`, `derived(compute)`,
  `effect(run)`, `untrack(compute)`, `batch(work)`, `window(options)`,
  `run(win, root)`, `set_error_hook(hook)`,
  `bridge_channel(channel, handler)`,
  `register_hotkey(accelerator, handler)`); `SPEC.md` §4 / §5 use the same
  names in their signatures.
- `maglev.ui` primitives will declare parameter names the same way when the
  module becomes registrable (item 1).
- Rebuild `maglev.dll` against the current `levitas-plugin` (ABI v2); older
  `lv` binaries built for ABI v1 will reject it until rebuilt.

## 3. Host event loop hook

**Status: open.** Needed by async event handlers, timers, channel messages,
animations driven by tasks while the window is open.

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

**Status: open.** Needed by the observer error hook (`core.set_error_hook`)
and the panic-style report.

`HostError` carries `kind` + `message` only. For the error hook and the
stderr report Maglev wants source location (file, line, column) and, when
available, a Levitas call stack for errors raised by script callbacks invoked
from native code (`Context::invoke` / `Context::call`). If Levitas prefers,
an opaque error value or a host-callable `format_error(err)` would do.

## 5. Future static / compile-resolvable programming model

**Status: open (future).** Needed by `maglev-compiler` (reserved crate) and
the runes/scoped APIs that were deliberately deferred from the runtime surface.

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
- No further kwargs work: native module functions now accept keyword arguments
  (item 2); host-value methods stay positional-only, which Maglev accepts.
- No change to `std.fs` is needed: Maglev reads image/SVG/font files itself
  through Rust (project-root relative), not through Levitas.
