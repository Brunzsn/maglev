/// Origin of an uncaught error crossing a framework boundary (SPEC §5.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorOrigin {
    Event,
    Effect,
    Thunk,
    Derived,
    Mount,
    Destroy,
    Task,
    Render,
}

impl ErrorOrigin {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Event => "event",
            Self::Effect => "effect",
            Self::Thunk => "thunk",
            Self::Derived => "derived",
            Self::Mount => "mount",
            Self::Destroy => "destroy",
            Self::Task => "task",
            Self::Render => "render",
        }
    }
}

/// What error observers registered with `core.set_error_hook` receive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorInfo {
    pub kind: String,
    pub message: String,
    pub origin: ErrorOrigin,
}

impl ErrorInfo {
    pub fn new(kind: impl Into<String>, message: impl Into<String>, origin: ErrorOrigin) -> Self {
        Self {
            kind: kind.into(),
            message: message.into(),
            origin,
        }
    }
}

/// The only outcome: runtime errors are panic-like and always abort
/// (SPEC §5.4). Observers cannot suppress the abort.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorDisposition {
    HardAbort,
}

type Observer = Box<dyn FnMut(&ErrorInfo)>;

/// Observer registry for the panic policy (SPEC §5.4).
///
/// `report` runs every registered observer in order and then returns
/// `HardAbort`; the adapter prints the trace, tears the window down and exits
/// nonzero. `TODO(impl)`: trace capture and teardown live in the plugin crate.
#[derive(Default)]
pub struct ErrorPolicy {
    observers: Vec<Observer>,
}

impl ErrorPolicy {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers an observer (`core.set_error_hook`). Observers are called in
    /// registration order for every uncaught error.
    pub fn add_observer(&mut self, observer: impl FnMut(&ErrorInfo) + 'static) {
        self.observers.push(Box::new(observer));
    }

    pub fn observer_count(&self) -> usize {
        self.observers.len()
    }

    /// Runs observers in order, then yields the hard-abort disposition.
    pub fn report(&mut self, info: &ErrorInfo) -> ErrorDisposition {
        for observer in &mut self.observers {
            observer(info);
        }
        ErrorDisposition::HardAbort
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::{ErrorDisposition, ErrorInfo, ErrorOrigin, ErrorPolicy};

    #[test]
    fn observers_run_in_order_and_cannot_suppress_the_abort() {
        let seen: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        let mut policy = ErrorPolicy::new();
        for tag in ["first", "second"] {
            let seen = Rc::clone(&seen);
            policy.add_observer(move |info| {
                seen.borrow_mut()
                    .push(format!("{tag}:{}:{}", info.kind, info.origin.as_str()));
            });
        }
        assert_eq!(policy.observer_count(), 2);
        let info = ErrorInfo::new("host", "boom", ErrorOrigin::Event);
        assert_eq!(policy.report(&info), ErrorDisposition::HardAbort);
        assert_eq!(
            *seen.borrow(),
            vec![
                "first:host:event".to_owned(),
                "second:host:event".to_owned()
            ]
        );
    }
}
