#[cfg(target_os = "macos")]
use tauri::menu::Submenu;
#[cfg(target_os = "windows")]
use tauri::tray::{MouseButton, MouseButtonState, TrayIconEvent};
use tauri::{
    image::Image,
    menu::{Menu, MenuId, MenuItem, MenuItemKind, PredefinedMenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, Result,
};
use tauri_plugin_windows::FlashVoiceWindow;

use std::sync::RwLock;

use crate::SupportedLocale;

#[cfg(target_os = "macos")]
pub fn update_menu_item_text<R: tauri::Runtime>(
    submenu: &Submenu<R>,
    menu_item_id: FlashVoiceMenuItem,
    text: &str,
) {
    let menu_id: MenuId = menu_item_id.into();
    if let Some(MenuItemKind::MenuItem(menu_item)) = submenu.get(&menu_id) {
        let _ = menu_item.set_text(text);
    }
}

pub const TRAY_ID: &str = "flashvoices-tray";

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrayTranslations {
    pub open_app: String,
    pub settings: String,
    pub check_update: String,
    pub about: String,
    pub quit: String,
    pub website: String,
}

#[derive(serde::Deserialize)]
struct LocaleMessages {
    tray: TrayTranslations,
}

impl TrayTranslations {
    pub fn get(locale: SupportedLocale) -> std::io::Result<Self> {
        let messages = match locale {
            SupportedLocale::En => {
                include_str!("../../../../src/lib/i18n/locales/en.json")
            }
            SupportedLocale::Zh => {
                include_str!("../../../../src/lib/i18n/locales/zh.json")
            }
            SupportedLocale::Tw => {
                include_str!("../../../../src/lib/i18n/locales/tw.json")
            }
            SupportedLocale::Ja => {
                include_str!("../../../../src/lib/i18n/locales/ja.json")
            }
        };

        serde_json::from_str::<LocaleMessages>(messages)
            .map(|messages| messages.tray)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
    }
}

pub struct LocaleState(pub RwLock<SupportedLocale>);

impl Default for LocaleState {
    fn default() -> Self {
        Self(RwLock::new(SupportedLocale::default()))
    }
}

pub fn get_current_locale<R: tauri::Runtime>(app: &AppHandle<R>) -> SupportedLocale {
    app.try_state::<LocaleState>()
        .map(|state| {
            *state.0.read().unwrap_or_else(|poisoned| {
                tracing::error!(
                    "Tray locale state lock was poisoned; using the last available value"
                );
                poisoned.into_inner()
            })
        })
        .unwrap_or_default()
}

pub fn set_current_locale<R: tauri::Runtime>(app: &AppHandle<R>, locale: SupportedLocale) {
    if let Some(state) = app.try_state::<LocaleState>() {
        *state.0.write().unwrap_or_else(|poisoned| {
            tracing::error!("Tray locale state lock was poisoned; recovering before updating it");
            poisoned.into_inner()
        }) = locale;
    }
}

pub mod menu_events {
    pub const OPEN_SETTINGS: &str = "menu:open-settings";
    pub const CHECK_UPDATE: &str = "menu:check-update";
    pub const SHOW_ABOUT: &str = "menu:show-about";
}

pub enum FlashVoiceMenuItem {
    TrayAbout,
    TrayOpenWindow,
    TrayCheckUpdate,
    TrayQuitApp,
    MenuSettings,
    MenuAbout,
    MenuCheckUpdate,
    MenuWebsite,
}

impl From<FlashVoiceMenuItem> for MenuId {
    fn from(value: FlashVoiceMenuItem) -> Self {
        match value {
            FlashVoiceMenuItem::TrayAbout => "flashvoice_tray_about",
            FlashVoiceMenuItem::TrayOpenWindow => "flashvoice_tray_open",
            FlashVoiceMenuItem::TrayCheckUpdate => "flashvoice_tray_check_update",
            FlashVoiceMenuItem::TrayQuitApp => "flashvoice_tray_quit",

            FlashVoiceMenuItem::MenuSettings => "flashvoice_menu_settings",
            FlashVoiceMenuItem::MenuAbout => "flashvoice_menu_about",
            FlashVoiceMenuItem::MenuCheckUpdate => "flashvoice_menu_check_update",
            FlashVoiceMenuItem::MenuWebsite => "flashvoice_menu_website",
        }
        .into()
    }
}

impl From<MenuId> for FlashVoiceMenuItem {
    fn from(id: MenuId) -> Self {
        let id = id.0.as_str();
        match id {
            "flashvoice_tray_open" => FlashVoiceMenuItem::TrayOpenWindow,
            "flashvoice_tray_check_update" => FlashVoiceMenuItem::TrayCheckUpdate,
            "flashvoice_tray_quit" => FlashVoiceMenuItem::TrayQuitApp,
            "flashvoice_tray_about" => FlashVoiceMenuItem::TrayAbout,

            "flashvoice_menu_settings" => FlashVoiceMenuItem::MenuSettings,
            "flashvoice_menu_about" => FlashVoiceMenuItem::MenuAbout,
            "flashvoice_menu_check_update" => FlashVoiceMenuItem::MenuCheckUpdate,
            "flashvoice_menu_website" => FlashVoiceMenuItem::MenuWebsite,
            _ => unreachable!(),
        }
    }
}

pub trait Trayv2PluginExt<R: tauri::Runtime> {
    fn create_app_menu(&self) -> Result<()>;
    fn create_tray_menu(&self) -> Result<()>;
}

impl<T: tauri::Manager<tauri::Wry>> Trayv2PluginExt<tauri::Wry> for T {
    fn create_app_menu(&self) -> Result<()> {
        let app = self.app_handle();
        let locale = get_current_locale(app);
        let translations = TrayTranslations::get(locale)?;

        if cfg!(target_os = "macos") {
            if let Some(existing_menu) = app.menu() {
                let items = existing_menu.items()?;

                if !items.is_empty() {
                    if let MenuItemKind::Submenu(submenu) = &items[0] {
                        submenu.remove_at(0)?;

                        submenu.prepend(&menu_about(app, &translations)?)?;
                        submenu.insert(&menu_check_update(app, &translations)?, 1)?;

                        submenu.insert(&PredefinedMenuItem::separator(app)?, 2)?;
                        submenu.insert(&menu_settings(app, &translations)?, 3)?;
                    }
                }
                if items.len() > 1 {
                    existing_menu.remove(&items[1])?;
                }

                let items = existing_menu.items()?;
                if let Some(MenuItemKind::Submenu(help_submenu)) = items.last() {
                    help_submenu.append(&PredefinedMenuItem::separator(app)?)?;
                    help_submenu.append(&menu_website(app, &translations)?)?;
                }
            }
        }
        Ok(())
    }

    fn create_tray_menu(&self) -> Result<()> {
        let app = self.app_handle();
        let locale = get_current_locale(app);
        let translations = TrayTranslations::get(locale)?;

        let menu = Menu::with_items(
            app,
            &[
                &tray_open_window(app, &translations)?,
                &PredefinedMenuItem::separator(app)?,
                &menu_settings(app, &translations)?,
                &tray_check_update(app, &translations, false)?,
                &PredefinedMenuItem::separator(app)?,
                &tray_about(app, &translations, false)?,
                &tray_quit(app, &translations)?,
            ],
        )?;

        #[cfg(target_os = "macos")]
        let icon = Image::from_bytes(include_bytes!("../icons/tray_macos.png"))?;
        #[cfg(target_os = "windows")]
        let icon = Image::from_bytes(include_bytes!("../icons/tray_windows.png"))?;
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let icon = Image::from_bytes(include_bytes!("../icons/tray_macos.png"))?;

        let mut builder = TrayIconBuilder::with_id(TRAY_ID)
            .icon(icon)
            .icon_as_template(cfg!(target_os = "macos"))
            .tooltip("FlashVoice")
            .menu(&menu)
            .on_menu_event({
                move |app: &AppHandle, event| {
                    handle_menu_event(app, event.id.clone());
                }
            });

        #[cfg(target_os = "macos")]
        {
            builder = builder.show_menu_on_left_click(true);
        }

        #[cfg(target_os = "windows")]
        {
            builder = builder
                .show_menu_on_left_click(false)
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        let _ = FlashVoiceWindow::Main.show(app, None);
                    }
                });
        }

        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            builder = builder.show_menu_on_left_click(true);
        }

        builder.build(app)?;

        Ok(())
    }
}

pub fn menu_settings<R: tauri::Runtime>(
    app: &AppHandle<R>,
    translations: &TrayTranslations,
) -> Result<MenuItem<R>> {
    MenuItem::with_id(
        app,
        FlashVoiceMenuItem::MenuSettings,
        translations.settings.as_str(),
        true,
        Some("CmdOrCtrl+,"),
    )
}

fn menu_about<R: tauri::Runtime>(
    app: &AppHandle<R>,
    translations: &TrayTranslations,
) -> Result<MenuItem<R>> {
    MenuItem::with_id(
        app,
        FlashVoiceMenuItem::MenuAbout,
        translations.about.as_str(),
        true,
        None::<&str>,
    )
}

fn menu_check_update<R: tauri::Runtime>(
    app: &AppHandle<R>,
    translations: &TrayTranslations,
) -> Result<MenuItem<R>> {
    MenuItem::with_id(
        app,
        FlashVoiceMenuItem::MenuCheckUpdate,
        translations.check_update.as_str(),
        true,
        None::<&str>,
    )
}

fn menu_website<R: tauri::Runtime>(
    app: &AppHandle<R>,
    translations: &TrayTranslations,
) -> Result<MenuItem<R>> {
    MenuItem::with_id(
        app,
        FlashVoiceMenuItem::MenuWebsite,
        translations.website.as_str(),
        true,
        None::<&str>,
    )
}

pub fn tray_open_window<R: tauri::Runtime>(
    app: &AppHandle<R>,
    translations: &TrayTranslations,
) -> Result<MenuItem<R>> {
    MenuItem::with_id(
        app,
        FlashVoiceMenuItem::TrayOpenWindow,
        translations.open_app.as_str(),
        true,
        None::<&str>,
    )
}

pub fn tray_check_update<R: tauri::Runtime>(
    app: &AppHandle<R>,
    translations: &TrayTranslations,
    disabled: bool,
) -> Result<MenuItem<R>> {
    MenuItem::with_id(
        app,
        FlashVoiceMenuItem::TrayCheckUpdate,
        translations.check_update.as_str(),
        !disabled,
        None::<&str>,
    )
}

pub fn tray_about<R: tauri::Runtime>(
    app: &AppHandle<R>,
    translations: &TrayTranslations,
    disabled: bool,
) -> Result<MenuItem<R>> {
    MenuItem::with_id(
        app,
        FlashVoiceMenuItem::TrayAbout,
        translations.about.as_str(),
        !disabled,
        None::<&str>,
    )
}

pub fn tray_quit<R: tauri::Runtime>(
    app: &AppHandle<R>,
    translations: &TrayTranslations,
) -> Result<MenuItem<R>> {
    MenuItem::with_id(
        app,
        FlashVoiceMenuItem::TrayQuitApp,
        translations.quit.as_str(),
        true,
        Some("cmd+q"),
    )
}

pub fn handle_menu_event(app: &AppHandle<tauri::Wry>, menu_id: tauri::menu::MenuId) {
    match FlashVoiceMenuItem::from(menu_id) {
        FlashVoiceMenuItem::TrayOpenWindow => {
            let _ = FlashVoiceWindow::Main.show(app, None);
        }
        FlashVoiceMenuItem::TrayCheckUpdate => {
            if FlashVoiceWindow::Main.show(app, None).is_ok() {
                let _ = app.emit(menu_events::CHECK_UPDATE, ());
            }
        }
        FlashVoiceMenuItem::TrayQuitApp => {
            app.exit(0);
        }
        FlashVoiceMenuItem::MenuSettings => {
            if FlashVoiceWindow::Main.show(app, None).is_ok() {
                let _ = app.emit(menu_events::OPEN_SETTINGS, ());
            }
        }
        FlashVoiceMenuItem::MenuAbout => {
            if FlashVoiceWindow::Main.show(app, None).is_ok() {
                let _ = app.emit(menu_events::SHOW_ABOUT, ());
            }
        }
        FlashVoiceMenuItem::TrayAbout => {
            if FlashVoiceWindow::Main.show(app, None).is_ok() {
                let _ = app.emit(menu_events::SHOW_ABOUT, ());
            }
        }
        FlashVoiceMenuItem::MenuCheckUpdate => {
            if FlashVoiceWindow::Main.show(app, None).is_ok() {
                let _ = app.emit(menu_events::CHECK_UPDATE, ());
            }
        }
        FlashVoiceMenuItem::MenuWebsite => {
            let locale = get_current_locale(app);
            let url = locale.website_url();
            let _ = tauri_plugin_opener::open_url(&url, None::<&str>);
        }
    }
}
