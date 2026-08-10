mod ext;

pub use ext::*;

#[cfg(target_os = "macos")]
use tauri::menu::MenuItemKind;
use tauri::{
    menu::{Menu, PredefinedMenuItem},
    plugin::{Builder, TauriPlugin},
    AppHandle, Manager,
};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize, specta::Type,
)]
/// Locales supported by the native tray and application menus.
pub enum SupportedLocale {
    #[default]
    #[serde(rename = "en")]
    En,
    #[serde(rename = "zh")]
    Zh,
    #[serde(rename = "tw")]
    Tw,
    #[serde(rename = "ja")]
    Ja,
}

impl SupportedLocale {
    pub fn website_url(&self) -> String {
        "https://github.com/harry0703/FlashVoice".to_string()
    }
}

#[tauri::command]
#[specta::specta]
/// Returns a lightweight response used to verify that the tray plugin is available.
fn ping() -> Result<String, String> {
    Ok("trayv2 pong".to_string())
}

#[tauri::command]
#[specta::specta]
/// Updates the tray and application menu labels for the selected locale.
fn set_locale(app: AppHandle<tauri::Wry>, locale: SupportedLocale) -> Result<(), String> {
    let translations = TrayTranslations::get(locale).map_err(|error| error.to_string())?;
    set_current_locale(&app, locale);

    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let menu = Menu::with_items(
            &app,
            &[
                &tray_open_window(&app, &translations).map_err(|e| e.to_string())?,
                &PredefinedMenuItem::separator(&app).map_err(|e| e.to_string())?,
                &menu_settings(&app, &translations).map_err(|e| e.to_string())?,
                &tray_check_update(&app, &translations, false).map_err(|e| e.to_string())?,
                &PredefinedMenuItem::separator(&app).map_err(|e| e.to_string())?,
                &tray_about(&app, &translations, false).map_err(|e| e.to_string())?,
                &tray_quit(&app, &translations).map_err(|e| e.to_string())?,
            ],
        )
        .map_err(|e| e.to_string())?;

        tray.set_menu(Some(menu)).map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "macos")]
    {
        if let Some(menu) = app.menu() {
            if let Ok(items) = menu.items() {
                for item in items {
                    if let MenuItemKind::Submenu(submenu) = item {
                        update_menu_item_text(
                            &submenu,
                            FlashVoiceMenuItem::MenuSettings,
                            translations.settings.as_str(),
                        );
                        update_menu_item_text(
                            &submenu,
                            FlashVoiceMenuItem::MenuAbout,
                            translations.about.as_str(),
                        );
                        update_menu_item_text(
                            &submenu,
                            FlashVoiceMenuItem::MenuCheckUpdate,
                            translations.check_update.as_str(),
                        );
                        update_menu_item_text(
                            &submenu,
                            FlashVoiceMenuItem::MenuWebsite,
                            translations.website.as_str(),
                        );
                    }
                }
            }
        }
    }

    Ok(())
}

#[tauri::command]
#[specta::specta]
/// Returns the locale currently used by native menus.
fn get_locale(app: AppHandle<tauri::Wry>) -> SupportedLocale {
    get_current_locale(&app)
}

const PLUGIN_NAME: &str = "trayv2";

fn make_specta_builder() -> tauri_specta::Builder<tauri::Wry> {
    tauri_specta::Builder::<tauri::Wry>::new()
        .plugin_name(PLUGIN_NAME)
        .commands(tauri_specta::collect_commands![
            ping, set_locale, get_locale
        ])
        .typ::<SupportedLocale>()
}

pub fn init() -> TauriPlugin<tauri::Wry> {
    let specta_builder = make_specta_builder();
    Builder::new(PLUGIN_NAME)
        .invoke_handler(specta_builder.invoke_handler())
        .setup(move |app, _api| {
            let specta_builder = make_specta_builder();
            specta_builder.mount_events(app);
            app.manage(LocaleState::default());
            Ok(())
        })
        .build()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn loads_tray_translations_from_every_frontend_locale() {
        for locale in [
            SupportedLocale::En,
            SupportedLocale::Zh,
            SupportedLocale::Tw,
            SupportedLocale::Ja,
        ] {
            let translations =
                TrayTranslations::get(locale).expect("tray translations should be valid");

            assert!(
                [
                    translations.open_app,
                    translations.settings,
                    translations.check_update,
                    translations.about,
                    translations.quit,
                    translations.website,
                ]
                .iter()
                .all(|value| !value.trim().is_empty()),
                "tray translations should not contain empty values for {locale:?}"
            );
        }
    }

    #[test]
    fn export_types() {
        make_specta_builder()
            .export(
                specta_typescript::Typescript::default()
                    .header("// @ts-nocheck\n\n")
                    .formatter(flashvoice_utils::format_generated_typescript)
                    .bigint(specta_typescript::BigIntExportBehavior::Number),
                "./js/bindings.gen.ts",
            )
            .unwrap()
    }
}
