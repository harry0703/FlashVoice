use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use uuid::Uuid;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, specta::Type, PartialEq, Eq, Hash)]
#[serde(tag = "type", content = "value")]
pub enum FlashVoiceWindow {
    #[serde(rename = "main")]
    Main,
    #[serde(rename = "indicator")]
    Indicator,
}

impl std::fmt::Display for FlashVoiceWindow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Main => write!(f, "main"),
            Self::Indicator => write!(f, "indicator"),
        }
    }
}

impl std::str::FromStr for FlashVoiceWindow {
    type Err = strum::ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "main" => return Ok(Self::Main),
            "indicator" => return Ok(Self::Indicator),
            _ => {}
        }

        Err(strum::ParseError::VariantNotFound)
    }
}

#[derive(
    Debug,
    serde::Serialize,
    serde::Deserialize,
    specta::Type,
    strum::EnumString,
    PartialEq,
    Eq,
    Hash,
)]
pub enum KnownPosition {
    #[serde(rename = "left-half")]
    LeftHalf,
    #[serde(rename = "right-half")]
    RightHalf,
    #[serde(rename = "center")]
    Center,
}

fn calculate_indicator_position(
    work_area_position: LogicalPosition<f64>,
    work_area_size: LogicalSize<f64>,
    window_size: LogicalSize<f64>,
) -> LogicalPosition<f64> {
    let min_x = work_area_position.x;
    let min_y = work_area_position.y;
    let max_x = (work_area_position.x + work_area_size.width - window_size.width).max(min_x);
    let max_y = (work_area_position.y + work_area_size.height - window_size.height).max(min_y);

    let centered_x = work_area_position.x + (work_area_size.width - window_size.width) / 2.0;
    let edge_gap = window_size.height / 2.0;
    let bottom_y = max_y - edge_gap;

    LogicalPosition::new(centered_x.clamp(min_x, max_x), bottom_y.clamp(min_y, max_y))
}

impl FlashVoiceWindow {
    pub fn label(&self) -> String {
        self.to_string()
    }

    pub fn title(&self) -> String {
        match self {
            Self::Main => "FlashVoice".into(),
            Self::Indicator => "FlashVoice".into(),
        }
    }

    pub fn get(&self, app: &AppHandle<tauri::Wry>) -> Option<WebviewWindow> {
        let label = self.label();
        app.get_webview_window(&label)
    }

    pub fn get_default_size(&self) -> LogicalSize<f64> {
        match self {
            Self::Main => LogicalSize::new(1100.0, 700.0),
            Self::Indicator => LogicalSize::new(280.0, 34.0),
        }
    }

    pub fn get_min_size(&self) -> LogicalSize<f64> {
        match self {
            Self::Main => LogicalSize::new(1000.0, 700.0),
            Self::Indicator => LogicalSize::new(120.0, 34.0),
        }
    }

    pub fn position(
        &self,
        app: &AppHandle<tauri::Wry>,
        pos: KnownPosition,
    ) -> Result<(), crate::Error> {
        if let Some(window) = self.get(app) {
            let monitor = match window.current_monitor()? {
                Some(m) => Some(m),
                None => match window.primary_monitor()? {
                    Some(m) => Some(m),
                    None => window.available_monitors()?.into_iter().next(),
                },
            }
            .ok_or(crate::Error::MonitorNotFound)?;

            let monitor_size = monitor.size();
            let window_size = window.outer_size()?;

            let scale_factor = window.scale_factor()?;
            let logical_monitor_width = monitor_size.width as f64 / scale_factor;
            let logical_monitor_height = monitor_size.height as f64 / scale_factor;
            let logical_window_width = window_size.width as f64 / scale_factor;
            let logical_window_height = window_size.height as f64 / scale_factor;

            let split_point = logical_monitor_width * 0.5;

            let y = (logical_monitor_height - logical_window_height) / 2.0;
            let x = match pos {
                KnownPosition::LeftHalf => split_point - logical_window_width,
                KnownPosition::RightHalf => split_point,
                KnownPosition::Center => split_point - logical_window_width / 2.0,
            };

            let x = x.max(0.0).min(logical_monitor_width - logical_window_width);
            let y = y
                .max(0.0)
                .min(logical_monitor_height - logical_window_height);

            window.set_position(LogicalPosition::new(x, y))?;
        }

        Ok(())
    }

    fn position_indicator_bottom_center(&self, window: &WebviewWindow) -> Result<(), crate::Error> {
        let monitor = match window.current_monitor()? {
            Some(m) => Some(m),
            None => match window.primary_monitor()? {
                Some(m) => Some(m),
                None => window.available_monitors()?.into_iter().next(),
            },
        };

        let Some(monitor) = monitor else {
            tracing::debug!("No monitor found when positioning indicator");
            return Ok(());
        };

        let scale_factor = monitor.scale_factor();
        let work_area = monitor.work_area();
        let work_area_position = work_area.position.to_logical::<f64>(scale_factor);
        let work_area_size = work_area.size.to_logical::<f64>(scale_factor);

        let window_logical_size = self.get_default_size();
        let position =
            calculate_indicator_position(work_area_position, work_area_size, window_logical_size);

        tracing::debug!(
            monitor = ?monitor.name(),
            scale_factor,
            work_area_x = work_area_position.x,
            work_area_y = work_area_position.y,
            work_area_width = work_area_size.width,
            work_area_height = work_area_size.height,
            indicator_x = position.x,
            indicator_y = position.y,
            "Positioned the live transcription indicator within the monitor work area"
        );
        let _ = window.set_position(position);
        Ok(())
    }

    fn hide(&self, app: &AppHandle<tauri::Wry>) -> Result<(), crate::Error> {
        if let Some(window) = self.get(app) {
            window.hide()?;
        }

        Ok(())
    }

    fn destroy(&self, app: &AppHandle<tauri::Wry>) -> Result<(), crate::Error> {
        if let Some(window) = self.get(app) {
            window.destroy()?;
        }

        Ok(())
    }

    pub fn is_visible(&self, app: &AppHandle<tauri::Wry>) -> Result<bool, crate::Error> {
        self.get(app).map_or(Ok(false), |w| {
            w.is_visible().map_err(crate::Error::TauriError)
        })
    }

    pub fn show(
        &self,
        app: &AppHandle<tauri::Wry>,
        query: Option<String>,
    ) -> Result<WebviewWindow, crate::Error> {
        let (window, created) = match self.get(app) {
            Some(window) => (window, false),
            None => {
                let mut url = match self {
                    Self::Main => "/".to_string(),
                    Self::Indicator => "/indicator".to_string(),
                };

                if let Some(q) = query {
                    url = format!("{url}?{q}");
                }

                (self.window_builder(app, url).build()?, true)
            }
        };

        if created {
            let default_size = self.get_default_size();
            let min_size = self.get_min_size();

            match self {
                Self::Main => {
                    // window.set_maximizable(true)?;
                    // window.set_minimizable(true)?;

                    window.set_size(default_size)?;
                    window.set_min_size(Some(min_size))?;
                    if cfg!(any(target_os = "windows", target_os = "linux")) {
                        window.set_decorations(false)?;
                        window.set_shadow(true)?;
                    }
                    app.window_restore_state(FlashVoiceWindow::Main)?;
                    window.center()?;
                }
                Self::Indicator => {
                    let _ = window.set_size(default_size);
                    let _ = window.set_min_size(Some(min_size));
                    let _ = window.set_decorations(false);
                    let _ = window.set_shadow(false);
                    let _ = window.set_always_on_top(true);
                    let _ = window.set_skip_taskbar(true);
                    let _ = window.set_focusable(false);
                    #[cfg(not(target_os = "linux"))]
                    window.set_resizable(false)?;
                }
            };
        }

        if self == &Self::Indicator {
            let _ = self.position_indicator_bottom_center(&window);
        }

        // Skip focus for indicator to avoid stealing focus from other apps
        if self != &Self::Indicator {
            #[cfg(target_os = "windows")]
            {
                if window.is_minimized()? {
                    window.unminimize()?;
                }
            }
            window.set_focus()?;
        }
        window.show()?;

        if self == &Self::Main {
            if let Err(error) = app.handle_main_window_visibility(true) {
                tracing::error!(%error, "Failed to update main-window visibility state");
            }
        }

        Ok(window)
    }

    fn window_builder<'a>(
        &'a self,
        app: &'a AppHandle<tauri::Wry>,
        url: impl Into<std::path::PathBuf>,
    ) -> WebviewWindowBuilder<'a, tauri::Wry, AppHandle<tauri::Wry>> {
        let mut builder = WebviewWindow::builder(app, self.label(), WebviewUrl::App(url.into()))
            .title(self.title())
            .decorations(true)
            .visible(false);

        if self == &Self::Indicator {
            builder = builder
                .transparent(true)
                .decorations(false)
                .always_on_top(true)
                .skip_taskbar(true);
        }

        #[cfg(any(target_os = "windows", target_os = "linux"))]
        {
            if self == &Self::Main {
                builder = builder.decorations(false);
            }
        }

        #[cfg(target_os = "macos")]
        {
            if self == &Self::Main {
                builder = builder
                    .hidden_title(true)
                    .traffic_light_position(tauri::LogicalPosition::new(12.0, 20.0))
                    .title_bar_style(tauri::TitleBarStyle::Overlay);
            }
        }

        builder
    }
}

pub trait WindowsPluginExt<R: tauri::Runtime> {
    fn handle_main_window_visibility(&self, visible: bool) -> Result<(), crate::Error>;

    fn window_show(
        &self,
        window: FlashVoiceWindow,
        query: Option<String>,
    ) -> Result<WebviewWindow, crate::Error>;
    fn window_hide(&self, window: FlashVoiceWindow) -> Result<(), crate::Error>;
    fn window_destroy(&self, window: FlashVoiceWindow) -> Result<(), crate::Error>;
    fn window_position(
        &self,
        window: FlashVoiceWindow,
        pos: KnownPosition,
    ) -> Result<(), crate::Error>;
    fn window_resize_default(&self, window: FlashVoiceWindow) -> Result<(), crate::Error>;
    fn window_is_visible(&self, window: FlashVoiceWindow) -> Result<bool, crate::Error>;

    fn window_get_floating(&self, window: FlashVoiceWindow) -> Result<bool, crate::Error>;
    fn window_set_floating(&self, window: FlashVoiceWindow, v: bool) -> Result<(), crate::Error>;

    fn window_restore_state(&self, window: FlashVoiceWindow) -> Result<(), crate::Error>;

    fn window_save_state(&self, window: FlashVoiceWindow) -> Result<(), crate::Error>;
}

impl WindowsPluginExt<tauri::Wry> for AppHandle<tauri::Wry> {
    fn handle_main_window_visibility(&self, visible: bool) -> Result<(), crate::Error> {
        let state = self.state::<crate::ManagedState>();
        let mut guard = state.lock().map_err(|_| crate::Error::StateLockPoisoned)?;

        let window_state = guard.windows.entry(FlashVoiceWindow::Main).or_default();

        if window_state.visible != visible {
            let previous_visible = window_state.visible;
            window_state.visible = visible;

            let event_name = if visible {
                "show_main_window"
            } else {
                "hide_main_window"
            };

            let session_id = if !previous_visible && visible {
                let new_session_id = Uuid::new_v4().to_string();
                window_state.id = new_session_id.clone();
                new_session_id
            } else {
                window_state.id.clone()
            };

            tracing::info!(
                event = event_name,
                session_id,
                "Main-window visibility changed"
            );
        }

        Ok(())
    }

    fn window_show(
        &self,
        window: FlashVoiceWindow,
        query: Option<String>,
    ) -> Result<WebviewWindow, crate::Error> {
        window.show(self, query)
    }

    fn window_hide(&self, window: FlashVoiceWindow) -> Result<(), crate::Error> {
        window.hide(self)
    }

    fn window_destroy(&self, window: FlashVoiceWindow) -> Result<(), crate::Error> {
        window.destroy(self)
    }

    fn window_position(
        &self,
        window: FlashVoiceWindow,
        pos: KnownPosition,
    ) -> Result<(), crate::Error> {
        window.position(self, pos)
    }

    fn window_resize_default(&self, window: FlashVoiceWindow) -> Result<(), crate::Error> {
        if let Some(w) = window.get(self) {
            let default_size = window.get_default_size();
            w.set_size(default_size)?;
        }

        Ok(())
    }

    fn window_is_visible(&self, window: FlashVoiceWindow) -> Result<bool, crate::Error> {
        window.is_visible(self)
    }

    fn window_get_floating(&self, window: FlashVoiceWindow) -> Result<bool, crate::Error> {
        let app = self.app_handle();
        let state = app.state::<crate::ManagedState>();

        let v = {
            let guard = state.lock().map_err(|_| crate::Error::StateLockPoisoned)?;
            guard
                .windows
                .get(&window)
                .map(|w| w.floating)
                .unwrap_or(false)
        };

        Ok(v)
    }

    fn window_set_floating(&self, window: FlashVoiceWindow, v: bool) -> Result<(), crate::Error> {
        let app = self.app_handle();
        let state = app.state::<crate::ManagedState>();

        if let Some(w) = window.get(self) {
            w.set_always_on_top(v)?;

            {
                let mut guard = state.lock().map_err(|_| crate::Error::StateLockPoisoned)?;
                guard.windows.entry(window).or_default().floating = v;
            }
        }

        Ok(())
    }

    fn window_restore_state(&self, window: FlashVoiceWindow) -> Result<(), crate::Error> {
        use tauri_plugin_window_state::{AppHandleExt, StateFlags, WindowExt};
        {
            let filename = AppHandleExt::filename(self);
            let app_data_dir = self
                .path()
                .app_data_dir()
                .map_err(crate::Error::TauriError)?;
            let path = app_data_dir.join(filename);
            if !path.exists() {
                tracing::info!("Window state file does not exist; skipping state restoration");
                // center the window
                return Ok(());
            }
        }

        if let Some(tauri_window) = window.get(self) {
            if let Err(e) = tauri_window.restore_state(StateFlags::POSITION | StateFlags::SIZE) {
                tracing::warn!("Failed to restore window state: {}", e);
            } else {
                tracing::info!("Window state restored");
            }
        }

        Ok(())
    }

    fn window_save_state(&self, window: FlashVoiceWindow) -> Result<(), crate::Error> {
        use tauri_plugin_window_state::{AppHandleExt, StateFlags};

        let _ = self.save_window_state(StateFlags::POSITION | StateFlags::SIZE);
        tracing::info!(window = %window, "Window state saved");

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indicator_uses_work_area_instead_of_full_monitor() {
        let position = calculate_indicator_position(
            LogicalPosition::new(0.0, 24.0),
            LogicalSize::new(1_440.0, 800.0),
            LogicalSize::new(280.0, 34.0),
        );

        assert_eq!(position.x, 580.0);
        assert_eq!(position.y, 773.0);
        assert_eq!(position.y + 34.0, 807.0);
    }

    #[test]
    fn indicator_respects_secondary_monitor_origin_and_side_dock() {
        let position = calculate_indicator_position(
            LogicalPosition::new(-1_920.0, 40.0),
            LogicalSize::new(1_840.0, 1_000.0),
            LogicalSize::new(280.0, 34.0),
        );

        assert_eq!(position.x, -1_140.0);
        assert_eq!(position.y, 989.0);
    }

    #[test]
    fn indicator_stays_inside_tiny_work_area() {
        let position = calculate_indicator_position(
            LogicalPosition::new(100.0, 200.0),
            LogicalSize::new(120.0, 20.0),
            LogicalSize::new(280.0, 34.0),
        );

        assert_eq!(position, LogicalPosition::new(100.0, 200.0));
    }
}
