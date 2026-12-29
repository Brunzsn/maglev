# Agent instructions

Maglev is a GUI framework for the Levitas language. This repository is currently
**scaffolding**: design documents + a compilable stub workspace. Most functions
are placeholders; do not mistake a type or signature for a finished feature.

## Read first

- `SPEC.md` - normative contract for the public Levitas-facing API and
  behaviour. If you change a public name, prop, or semantic, update `SPEC.md`
  in the same change.
- `ARCHITECTURE.md` - crate boundaries, data flow, dependency policy and the
  parts of each crate that are still stubs.
- `LEVITAS_CHANGES.md` - Levitas-side changes Maglev depends on. Do not
  invent workarounds in Maglev for things listed there.

## Build and check

Use `cargo` from the workspace root (Windows 11 is the only first-class target
for now):

```powershell
cargo fmt -p maglev -p maglev-reactive -p maglev-style -p maglev-layout -p maglev-text -p maglev-render -p maglev-motion -p maglev-platform -p maglev-widgets -p maglev-engine -p maglev-compiler -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo check --workspace --all-targets
cargo test --workspace
```

The `maglev` plugin crate has a path dependency on `../Levitas/crates/plugin`
(a sibling checkout of the Levitas workspace). Keep it that way; do not vendor
Levitas into this repository.

**Never run `cargo fmt --all` or plain `cargo fmt` here:** it follows the path
dependency into `../Levitas` and reformats the whole Levitas checkout. Always
pass explicit `-p` package flags (the list above) so only Maglev crates are
formatted.

## Rules for this phase (scaffolding)

- **Docs + stubs workspace.** Do not implement whole subsystems unless asked.
  A stub must compile, must not panic in tests, and must say what is missing.
- **Lightweight crates.** Do not add third-party dependencies while scaffolding.
  Planned crates are listed in `Cargo.toml` (comments) and `ARCHITECTURE.md`.
- **Pure Rust engine, thin Levitas adapter.** Only the `maglev` plugin crate may
  depend on `levitas-plugin`. Engine crates never mention Levitas types.
- **`#![forbid(unsafe_code)]`** in every crate. Any future FFI glue belongs in
  the plugin adapter and must be encapsulated and documented.
- No `unwrap()` / `expect()` / panics in library paths unless a test or a
  clearly documented invariant. Return errors or leave `TODO(impl)`.
- Keep the module and crate names in `SPEC.md` / `ARCHITECTURE.md` in sync
  with the code.
- Use `TODO(impl):` for missing implementation, `TODO(design):` for open design
  questions that must be raised before implementing.

## Style

- snake_case for functions, props and style keys; PascalCase for
  `maglev.component` battery components and Rust types.
- Error kinds follow Levitas conventions (`"host"`, `"io"`, `"type"`,
  `"value"`, `"arity"`).
- Keep comments short and factual; link to `SPEC.md §x.y` where useful.
