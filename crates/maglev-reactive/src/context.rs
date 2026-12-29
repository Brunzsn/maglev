//! Component-scoped context (`provide` / `inject`) - RESERVED for the future
//! compiler layer (SPEC §4.8, §14).
//!
//! The runtime API deliberately exposes no context functions in 0.1: without
//! compiler-wrapped component instances there is no reliable "current
//! component" to scope values to. When Levitas gains compile-resolvable
//! components (LEVITAS_CHANGES.md §5), this module becomes the runtime store
//! behind scoped `provide`/`inject`.

/// Reserved marker for the component-instance context stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContextScope {
    /// Depth of the component scope stack this handle refers to.
    pub depth: u32,
}

impl ContextScope {
    /// Root scope: no component instance is active.
    pub const ROOT: Self = Self { depth: 0 };
}

/// Opaque context key (type + name identity) used by future `provide`/`inject`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ContextKey(&'static str);

impl ContextKey {
    pub const fn new(name: &'static str) -> Self {
        Self(name)
    }

    pub const fn name(&self) -> &'static str {
        self.0
    }
}
