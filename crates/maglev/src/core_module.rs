//! Native `maglev.core` module exports (SPEC §4, §5).
//!
//! Only `state` is minimally functional in the scaffolding phase: it returns a
//! `signal` host value. The remaining exports document their contract and
//! return a scaffolding error until the engine is implemented.
//!
//! Export parameter names are declared in `export_module!` (`lib.rs`), so all
//! ten functions accept keyword arguments (plugin ABI v2). Host-value methods
//! (`signal.get`, `signal.set`, `signal.update`) stay positional-only per
//! Levitas rules.

use std::cell::RefCell;
use std::rc::Rc;

use levitas_plugin::{Context, Error, HostType, NativeResult, Value, arity};

/// Host value behind `maglev.core.state(initial)` (SPEC §4.1): a shallow,
/// isolate-local signal handle. Clones share one value.
#[derive(Clone)]
pub struct Signal {
    value: Rc<RefCell<Value>>,
}

impl Signal {
    pub fn new(initial: Value) -> Self {
        Self {
            value: Rc::new(RefCell::new(initial)),
        }
    }

    /// `signal.get()` - reads the current value.
    pub fn get(&self) -> Value {
        self.value.borrow().clone()
    }

    /// `signal.set(v)` - replaces the value. TODO(impl): mark subscribers dirty.
    pub fn set(&self, next: Value) {
        *self.value.borrow_mut() = next;
    }
}

fn signal_get(_ctx: &mut Context, signal: &Signal, _args: &[Value]) -> NativeResult {
    Ok(signal.get())
}

fn signal_set(_ctx: &mut Context, signal: &Signal, args: &[Value]) -> NativeResult {
    signal.set(args[0].clone());
    Ok(Value::none())
}

fn signal_update(ctx: &mut Context, signal: &Signal, args: &[Value]) -> NativeResult {
    let current = signal.get();
    let next = ctx.call(&args[0], &[current])?;
    signal.set(next.clone());
    Ok(next)
}

/// Host type descriptor for `signal` (methods: `get`, `set`, `update`).
pub fn signal_type() -> HostType<Signal> {
    HostType::new("signal")
        .read_only_method("get", arity::exact(0), signal_get)
        .mutating_method("set", arity::exact(1), signal_set)
        .mutating_method("update", arity::exact(1), signal_update)
}

/// Scaffolding error returned by exports that are not implemented yet.
fn stub(name: &str) -> Error {
    Error::new(
        "host",
        format!("maglev.core.{name} is a scaffolding stub; see SPEC.md"),
    )
}

pub(crate) fn api_state(ctx: &mut Context, args: &[Value]) -> NativeResult {
    ctx.wrap_host(Signal::new(args[0].clone()))
}

pub(crate) fn api_derived(_ctx: &mut Context, _args: &[Value]) -> NativeResult {
    Err(stub("derived"))
}

pub(crate) fn api_effect(_ctx: &mut Context, _args: &[Value]) -> NativeResult {
    Err(stub("effect"))
}

pub(crate) fn api_untrack(_ctx: &mut Context, _args: &[Value]) -> NativeResult {
    Err(stub("untrack"))
}

pub(crate) fn api_batch(_ctx: &mut Context, _args: &[Value]) -> NativeResult {
    Err(stub("batch"))
}

pub(crate) fn api_window(_ctx: &mut Context, _args: &[Value]) -> NativeResult {
    Err(stub("window"))
}

pub(crate) fn api_run(_ctx: &mut Context, _args: &[Value]) -> NativeResult {
    Err(stub("run"))
}

pub(crate) fn api_set_error_hook(_ctx: &mut Context, _args: &[Value]) -> NativeResult {
    Err(stub("set_error_hook"))
}

pub(crate) fn api_bridge_channel(_ctx: &mut Context, _args: &[Value]) -> NativeResult {
    Err(stub("bridge_channel"))
}

pub(crate) fn api_register_hotkey(_ctx: &mut Context, _args: &[Value]) -> NativeResult {
    Err(stub("register_hotkey"))
}

// Note: host values (`Value`) can only be created once the Levitas plugin entry
// point has installed the host API, so adapter tests run through `lv` scripts
// (or an embedding harness), not through plain `cargo test` constructors.
