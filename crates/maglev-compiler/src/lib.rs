#![forbid(unsafe_code)]

//! Reserved placeholder crate.
//!
//! Maglev's runtime works without a compiler: reactivity is explicit
//! (`state` / `derived` / `effect`), props accept thunks, `value: signal` binds
//! two-way. This crate is deliberately empty until Levitas decides how
//! compile-time extensibility works.
//!
//! Reserved purposes (`LEVITAS_CHANGES.md` §5, `SPEC.md` §14):
//! - rune sugar: `count = state(0)` rewritten to `Signal::get/set`;
//! - component auto-wrapping for scoped `on_mount`/`on_destroy`/`provide`/`inject`;
//! - auto-reactive prop bindings;
//! - static checks that turn heavy runtime errors (bad prop/style keys, arity)
//!   into compile errors;
//! - lints shipped with Maglev.
//!
//! Nothing here should be implemented before Levitas exposes a macro /
//! compiler-hook / lint extension point.

/// Human-readable summary of what this crate is reserved for.
pub const RESERVED_PURPOSE: &str = "reserved for future Levitas compiler integration: \
rune sugar, component auto-wrapping, scoped context, static prop/style checks, lints";

/// Placeholder anchor type; replace with the real compiler integration when
/// the Levitas extension point exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Reserved;

impl Reserved {
    pub fn purpose(&self) -> &'static str {
        RESERVED_PURPOSE
    }
}

#[cfg(test)]
mod tests {
    use super::{RESERVED_PURPOSE, Reserved};

    #[test]
    fn placeholder_is_honest() {
        assert!(RESERVED_PURPOSE.contains("reserved"));
        assert_eq!(Reserved.purpose(), RESERVED_PURPOSE);
    }
}
