use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process,
};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::prayer::{DHAKA_ID, ReminderSettings};

pub const MIN_IDLE_COLLAPSE_DELAY_SECS: u32 = 5;
pub const MAX_IDLE_COLLAPSE_DELAY_SECS: u32 = 300;
pub const MIN_ANIMATION_MS: u32 = 100;
pub const MAX_ANIMATION_MS: u32 = 1500;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct AnimationSettings {
    expand_ms: u32,
    shrink_ms: u32,
}

impl Default for AnimationSettings {
    fn default() -> Self {
        Self {
            expand_ms: 675,
            shrink_ms: 675,
        }
    }
}

impl AnimationSettings {
    pub fn duration_ms(self, expanding: bool) -> u32 {
        let duration = if expanding {
            self.expand_ms
        } else {
            self.shrink_ms
        };
        duration.clamp(MIN_ANIMATION_MS, MAX_ANIMATION_MS)
    }

    pub fn set_duration_ms(&mut self, expanding: bool, duration: u32) {
        let duration = duration.clamp(MIN_ANIMATION_MS, MAX_ANIMATION_MS);
        if expanding {
            self.expand_ms = duration;
        } else {
            self.shrink_ms = duration;
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Background {
    #[default]
    Black,
    Charcoal,
}

impl Background {
    pub fn color(self) -> u32 {
        match self {
            Self::Black => 0x000000,
            Self::Charcoal => 0x202020,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Corners {
    #[default]
    Rounded,
    Square,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertSound {
    Notification,
    Prayer,
    Pomodoro,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct NotificationSounds {
    notification: SoundSetting,
    prayer: SoundSetting,
    pomodoro: SoundSetting,
}

impl NotificationSounds {
    pub fn get(&self, sound: AlertSound) -> &SoundSetting {
        match sound {
            AlertSound::Notification => &self.notification,
            AlertSound::Prayer => &self.prayer,
            AlertSound::Pomodoro => &self.pomodoro,
        }
    }

    pub fn get_mut(&mut self, sound: AlertSound) -> &mut SoundSetting {
        match sound {
            AlertSound::Notification => &mut self.notification,
            AlertSound::Prayer => &mut self.prayer,
            AlertSound::Pomodoro => &mut self.pomodoro,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct SoundSetting {
    pub enabled: bool,
    pub custom_file: Option<PathBuf>,
}

impl Default for SoundSetting {
    fn default() -> Self {
        Self {
            enabled: true,
            custom_file: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NotchPage {
    Music,
    PrayerTimes,
    Pomodoro,
    FileShelf,
    Clipboard,
}

impl NotchPage {
    pub const DEFAULT_ORDER: [Self; 5] = [
        Self::Music,
        Self::PrayerTimes,
        Self::Pomodoro,
        Self::FileShelf,
        Self::Clipboard,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Music => "Music",
            Self::PrayerTimes => "Prayer Times",
            Self::Pomodoro => "Pomodoro",
            Self::FileShelf => "File Shelf",
            Self::Clipboard => "Clipboard",
        }
    }
}

fn deserialize_page_order<'de, D>(deserializer: D) -> Result<[NotchPage; 5], D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Value::deserialize(deserializer)?;
    let order = serde_json::from_value::<Vec<NotchPage>>(value)
        .ok()
        .and_then(|mut order| {
            if order.len() == 3
                && !order.contains(&NotchPage::FileShelf)
                && !order.contains(&NotchPage::Clipboard)
            {
                order.push(NotchPage::FileShelf);
            }
            if order.len() == 4 && !order.contains(&NotchPage::Clipboard) {
                order.push(NotchPage::Clipboard);
            }
            <[NotchPage; 5]>::try_from(order).ok()
        })
        .filter(|order| {
            NotchPage::DEFAULT_ORDER
                .iter()
                .all(|page| order.contains(page))
        });
    Ok(order.unwrap_or(NotchPage::DEFAULT_ORDER))
}

fn deserialize_hidden_pages<'de, D>(deserializer: D) -> Result<Vec<NotchPage>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct AppearanceSettings {
    pub background: Background,
    pub corners: Corners,
    pub animation: AnimationSettings,
    pub notification_sounds: NotificationSounds,
    pub top_gap: u32,
    pub offset: u32,
    pub monitor: Option<String>,
    pub open_on_startup: bool,
    pub auto_minimal: bool,
    pub always_minimal: bool,
    pub sync_visualizer: bool,
    #[serde(deserialize_with = "deserialize_page_order")]
    pub page_order: [NotchPage; 5],
    #[serde(deserialize_with = "deserialize_hidden_pages")]
    hidden_pages: Vec<NotchPage>,
    pub idle_collapse_delay_secs: u32,
    pub prayer_city_id: u32,
    pub prayer_reminders: ReminderSettings,
    pub pomodoro_session_names: Vec<String>,
    pub pomodoro_repeat_sound: bool,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            background: Background::Black,
            corners: Corners::Rounded,
            animation: AnimationSettings::default(),
            notification_sounds: NotificationSounds::default(),
            top_gap: 0,
            offset: 5,
            monitor: None,
            open_on_startup: true,
            auto_minimal: false,
            always_minimal: false,
            sync_visualizer: false,
            page_order: NotchPage::DEFAULT_ORDER,
            hidden_pages: Vec::new(),
            idle_collapse_delay_secs: 20,
            prayer_city_id: DHAKA_ID,
            prayer_reminders: ReminderSettings::default(),
            pomodoro_session_names: Vec::new(),
            pomodoro_repeat_sound: true,
        }
    }
}

impl AppearanceSettings {
    pub fn page_visible(&self, page: NotchPage) -> bool {
        !self.hidden_pages.contains(&page)
    }

    pub fn visible_pages(&self) -> impl Iterator<Item = NotchPage> + '_ {
        self.page_order
            .into_iter()
            .filter(|page| self.page_visible(*page))
    }

    pub fn toggle_page_visibility(&mut self, page: NotchPage) {
        if self.page_visible(page) {
            self.hidden_pages.push(page);
        } else {
            self.hidden_pages.retain(|hidden| *hidden != page);
        }
    }

    pub fn idle_collapse_seconds(&self) -> u32 {
        self.idle_collapse_delay_secs
            .clamp(MIN_IDLE_COLLAPSE_DELAY_SECS, MAX_IDLE_COLLAPSE_DELAY_SECS)
    }

    pub fn load() -> Self {
        settings_directory()
            .as_deref()
            .map(Self::load_from)
            .unwrap_or_default()
    }

    pub fn save(&self) -> io::Result<()> {
        let directory =
            settings_directory().ok_or_else(|| io::Error::other("LOCALAPPDATA is unavailable"))?;
        self.save_to(&directory)
    }

    fn load_from(directory: &Path) -> Self {
        let Ok(bytes) = fs::read(directory.join("settings.json")) else {
            return Self::default();
        };
        let Ok(mut data) = serde_json::from_slice::<Value>(&bytes) else {
            return Self::default();
        };
        if let Some(settings) = data.as_object_mut()
            && !settings.contains_key("pomodoro_session_names")
            && let Some(Value::Array(mut names)) = settings.remove("pomodoro_labels")
        {
            // The old list started with a built-in name, even before the user added one.
            if names.first().and_then(Value::as_str) == Some("Study (DSA)") {
                names.remove(0);
            }
            settings.insert("pomodoro_session_names".to_owned(), Value::Array(names));
        }
        serde_json::from_value(data).unwrap_or_default()
    }

    fn save_to(&self, directory: &Path) -> io::Result<()> {
        let bytes = serde_json::to_vec_pretty(self)?;
        fs::create_dir_all(directory)?;
        let temp = directory.join(format!("settings.{}.tmp", process::id()));
        let result = fs::write(&temp, bytes)
            .and_then(|()| fs::rename(&temp, directory.join("settings.json")));
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        result
    }
}

pub(crate) fn settings_directory() -> Option<PathBuf> {
    env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .map(|path| path.join("wi-notch"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_and_malformed_files_use_defaults() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        let defaults = AppearanceSettings {
            background: Background::Black,
            corners: Corners::Rounded,
            animation: AnimationSettings::default(),
            notification_sounds: NotificationSounds::default(),
            top_gap: 0,
            offset: 5,
            monitor: None,
            open_on_startup: true,
            auto_minimal: false,
            always_minimal: false,
            sync_visualizer: false,
            page_order: NotchPage::DEFAULT_ORDER,
            hidden_pages: Vec::new(),
            idle_collapse_delay_secs: 20,
            prayer_city_id: DHAKA_ID,
            prayer_reminders: ReminderSettings::default(),
            pomodoro_session_names: Vec::new(),
            pomodoro_repeat_sound: true,
        };

        assert_eq!(AppearanceSettings::load_from(directory.path()), defaults);
        fs::write(directory.path().join("settings.json"), "invalid JSON")?;
        assert_eq!(AppearanceSettings::load_from(directory.path()), defaults);
        Ok(())
    }

    #[test]
    fn older_settings_get_the_new_defaults() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        fs::write(
            directory.path().join("settings.json"),
            r#"{"background":"charcoal","corners":"square"}"#,
        )?;

        let settings = AppearanceSettings::load_from(directory.path());
        assert_eq!(settings.background, Background::Charcoal);
        assert_eq!(settings.corners, Corners::Square);
        assert!(settings.open_on_startup);
        assert_eq!(settings.animation, AnimationSettings::default());
        for sound in [
            AlertSound::Notification,
            AlertSound::Prayer,
            AlertSound::Pomodoro,
        ] {
            let sound = settings.notification_sounds.get(sound);
            assert!(sound.enabled);
            assert!(sound.custom_file.is_none());
        }
        assert_eq!(settings.top_gap, 0);
        assert_eq!(settings.offset, 5);
        assert_eq!(settings.monitor, None);
        assert!(!settings.auto_minimal);
        assert!(!settings.always_minimal);
        assert!(!settings.sync_visualizer);
        assert_eq!(settings.page_order, NotchPage::DEFAULT_ORDER);
        assert_eq!(
            settings.visible_pages().count(),
            NotchPage::DEFAULT_ORDER.len()
        );
        assert_eq!(settings.idle_collapse_seconds(), 20);
        assert_eq!(settings.prayer_city_id, DHAKA_ID);
        assert_eq!(settings.prayer_reminders, ReminderSettings::default());
        assert!(settings.pomodoro_session_names.is_empty());
        assert!(settings.pomodoro_repeat_sound);
        Ok(())
    }

    #[test]
    fn legacy_page_order_appends_the_shelf_and_preserves_hidden_pages() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        fs::write(
            directory.path().join("settings.json"),
            r#"{"page_order":["pomodoro","music","prayer_times"],"hidden_pages":["music"]}"#,
        )?;
        let settings = AppearanceSettings::load_from(directory.path());
        assert_eq!(
            settings.page_order,
            [
                NotchPage::Pomodoro,
                NotchPage::Music,
                NotchPage::PrayerTimes,
                NotchPage::FileShelf,
                NotchPage::Clipboard,
            ]
        );
        assert!(!settings.page_visible(NotchPage::Music));
        assert!(settings.page_visible(NotchPage::FileShelf));
        assert!(settings.page_visible(NotchPage::Clipboard));
        Ok(())
    }

    #[test]
    fn four_page_order_appends_clipboard() {
        let settings: AppearanceSettings = serde_json::from_str(
            r#"{"page_order":["file_shelf","prayer_times","music","pomodoro"],"hidden_pages":["file_shelf"]}"#,
        )
        .unwrap();
        assert_eq!(
            settings.page_order,
            [
                NotchPage::FileShelf,
                NotchPage::PrayerTimes,
                NotchPage::Music,
                NotchPage::Pomodoro,
                NotchPage::Clipboard,
            ],
        );
        assert!(!settings.page_visible(NotchPage::FileShelf));
    }

    #[test]
    fn invalid_page_order_preserves_other_preferences() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        let file = directory.path().join("settings.json");
        for order in [
            r#"["music","music","pomodoro"]"#,
            r#"["music","pomodoro"]"#,
            r#"["music","prayer_times","unknown"]"#,
        ] {
            fs::write(
                &file,
                format!(r#"{{"background":"charcoal","page_order":{order}}}"#),
            )?;
            let settings = AppearanceSettings::load_from(directory.path());
            assert_eq!(settings.page_order, NotchPage::DEFAULT_ORDER);
            assert_eq!(settings.background, Background::Charcoal);
        }
        Ok(())
    }

    #[test]
    fn legacy_pomodoro_settings_keep_custom_names_only() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        let file = directory.path().join("settings.json");
        fs::write(&file, r#"{"pomodoro_labels":["Study (DSA)"]}"#)?;
        assert!(
            AppearanceSettings::load_from(directory.path())
                .pomodoro_session_names
                .is_empty()
        );

        fs::write(
            &file,
            r#"{"background":"charcoal","pomodoro_labels":["Study (DSA)","Work","Reading"]}"#,
        )?;
        let settings = AppearanceSettings::load_from(directory.path());
        assert_eq!(settings.pomodoro_session_names, ["Work", "Reading"]);
        assert_eq!(settings.background, Background::Charcoal);
        Ok(())
    }

    #[test]
    fn explicitly_saved_gap_survives_new_defaults() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        fs::write(directory.path().join("settings.json"), r#"{"top_gap":100}"#)?;
        assert_eq!(AppearanceSettings::load_from(directory.path()).top_gap, 100);
        Ok(())
    }

    #[test]
    fn saved_choices_are_loaded_and_can_be_overwritten() -> io::Result<()> {
        let temp = tempfile::tempdir()?;
        let directory = temp.path().join("wi-notch");
        let settings = AppearanceSettings {
            background: Background::Charcoal,
            corners: Corners::Square,
            animation: AnimationSettings {
                expand_ms: 400,
                shrink_ms: 850,
            },
            notification_sounds: NotificationSounds {
                notification: SoundSetting {
                    enabled: false,
                    custom_file: Some(PathBuf::from(r"C:\Sounds\message.wav")),
                },
                prayer: SoundSetting {
                    enabled: true,
                    custom_file: Some(PathBuf::from(r"C:\Sounds\prayer.wav")),
                },
                ..Default::default()
            },
            top_gap: 125,
            offset: 15,
            monitor: Some("DISPLAY2".into()),
            open_on_startup: false,
            auto_minimal: true,
            always_minimal: true,
            sync_visualizer: true,
            page_order: [
                NotchPage::Pomodoro,
                NotchPage::Music,
                NotchPage::PrayerTimes,
                NotchPage::FileShelf,
                NotchPage::Clipboard,
            ],
            hidden_pages: vec![NotchPage::Music],
            idle_collapse_delay_secs: 45,
            prayer_city_id: 5_128_581,
            prayer_reminders: ReminderSettings {
                before: true,
                at_start: false,
            },
            pomodoro_session_names: vec!["Study (DSA)".to_owned(), "Work".to_owned()],
            pomodoro_repeat_sound: false,
        };

        settings.save_to(&directory)?;
        assert_eq!(AppearanceSettings::load_from(&directory), settings);

        let defaults = AppearanceSettings::default();
        defaults.save_to(&directory)?;
        assert_eq!(AppearanceSettings::load_from(&directory), defaults);
        Ok(())
    }
}
