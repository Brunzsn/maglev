use std::collections::VecDeque;

use maglev_platform::{Backdrop, WindowCommand, WindowOptions};
use maglev_style::Color;

/// Engine-side reactive window model: the runtime behind `core.window` and the
/// `win.set_*` methods (SPEC §5.1). Mutations are recorded as
/// `WindowCommand`s for the platform layer and applied when the window exists.
#[derive(Debug, Clone)]
pub struct WindowModel {
    options: WindowOptions,
    commands: VecDeque<WindowCommand>,
    pub focused: bool,
    pub fullscreen: bool,
    pub maximized: bool,
}

impl WindowModel {
    pub fn new(options: WindowOptions) -> Self {
        Self {
            options,
            commands: VecDeque::new(),
            focused: false,
            fullscreen: false,
            maximized: false,
        }
    }

    pub fn options(&self) -> &WindowOptions {
        &self.options
    }

    pub fn set_title(&mut self, title: impl Into<String>) {
        let title = title.into();
        self.options.title.clone_from(&title);
        self.commands.push_back(WindowCommand::SetTitle(title));
    }

    pub fn set_size(&mut self, width: u32, height: u32) {
        self.options.size = (width, height);
        self.commands
            .push_back(WindowCommand::SetSize(width, height));
    }

    pub fn set_min_size(&mut self, size: Option<(u32, u32)>) {
        self.options.min_size = size;
        self.commands.push_back(WindowCommand::SetMinSize(size));
    }

    pub fn set_max_size(&mut self, size: Option<(u32, u32)>) {
        self.options.max_size = size;
        self.commands.push_back(WindowCommand::SetMaxSize(size));
    }

    pub fn set_resizable(&mut self, resizable: bool) {
        self.options.resizable = resizable;
        self.commands
            .push_back(WindowCommand::SetResizable(resizable));
    }

    pub fn set_decorations(&mut self, decorations: bool) {
        self.options.decorations = decorations;
        self.commands
            .push_back(WindowCommand::SetDecorations(decorations));
    }

    pub fn set_backdrop(&mut self, backdrop: Backdrop) {
        self.options.backdrop = backdrop;
        self.commands
            .push_back(WindowCommand::SetBackdrop(backdrop));
    }

    pub fn set_background_color(&mut self, color: Option<Color>) {
        self.options.background_color = color;
        self.commands
            .push_back(WindowCommand::SetBackgroundColor(color));
    }

    pub fn minimize(&mut self) {
        self.commands.push_back(WindowCommand::Minimize);
    }

    pub fn maximize(&mut self) {
        self.maximized = true;
        self.commands.push_back(WindowCommand::Maximize);
    }

    pub fn toggle_maximize(&mut self) {
        self.maximized = !self.maximized;
        self.commands.push_back(WindowCommand::ToggleMaximize);
    }

    pub fn set_fullscreen(&mut self, fullscreen: bool) {
        self.fullscreen = fullscreen;
        self.commands
            .push_back(WindowCommand::SetFullscreen(fullscreen));
    }

    pub fn focus(&mut self) {
        self.commands.push_back(WindowCommand::Focus);
    }

    /// Unconditional close (SPEC §5.3); does not run `on_close_requested`.
    pub fn close(&mut self) {
        self.commands.push_back(WindowCommand::Close);
    }

    /// Takes queued commands so the platform window can apply them in order.
    pub fn drain_commands(&mut self) -> Vec<WindowCommand> {
        self.commands.drain(..).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::WindowModel;
    use maglev_platform::{Backdrop, WindowCommand, WindowOptions};

    #[test]
    fn setters_update_options_and_queue_commands() {
        let mut model = WindowModel::new(WindowOptions::default());
        model.set_title("Counter");
        model.set_backdrop(Backdrop::Mica);
        model.close();
        assert_eq!(model.options().title, "Counter");
        assert_eq!(model.options().backdrop, Backdrop::Mica);
        assert_eq!(
            model.drain_commands(),
            vec![
                WindowCommand::SetTitle("Counter".to_owned()),
                WindowCommand::SetBackdrop(Backdrop::Mica),
                WindowCommand::Close,
            ]
        );
    }
}
