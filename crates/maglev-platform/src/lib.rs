#![forbid(unsafe_code)]

//! Windows 11 platform layer (scaffolding stubs).
//!
//! Wraps winit for windowing/input and Win32/DWM for the Windows 11 specifics
//! described in `SPEC.md` §5 / §7 and `ARCHITECTURE.md` §10. Only the value
//! types, the clipboard abstraction and the accelerator parser exist so far.

pub mod clipboard;
pub mod dnd;
pub mod event;
pub mod hotkeys;
pub mod ime;
pub mod system;
pub mod window;

pub use clipboard::{Clipboard, ClipboardContent, MemoryClipboard, PlatformError};
pub use dnd::DropData;
pub use event::{KeyEvent, Modifiers, MouseButton, PlatformEvent};
pub use hotkeys::{Accelerator, AcceleratorError};
pub use ime::ImeEvent;
pub use system::SystemAppearance;
pub use window::{Backdrop, WindowCommand, WindowOptions};
