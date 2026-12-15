//! Glo's fresh-profile preferences. Saved profiles and settings recovery
//! continue to use Hex's settings schema and defaults.

use crate::app_settings::{
    AppSettings, MeetingPolicy, MeetingProviderChoice, MeetingRetention, MeetingSettings,
};
use crate::dictation::ShortcutMode;
use crate::feedback::SoundSet;
use crate::transcription::models::{TranscriptionModelId, TranscriptionSelection};

impl AppSettings {
    pub(crate) fn fresh_profile() -> Self {
        let mut settings = AppSettings {
            release_microphone_while_idle: true,
            sound_theme: SoundSet::Soft,
            shortcut_mode: ShortcutMode::Toggle,
            transcription: TranscriptionSelection {
                model: TranscriptionModelId::WhisperLargeV3Turbo,
                language: "en".into(),
            },
            meetings: MeetingSettings {
                enabled: true,
                default_policy: MeetingPolicy::Ask,
                providers: vec![MeetingProviderChoice {
                    key: "meet.google.com".into(),
                    label: "Google Meet".into(),
                    policy: MeetingPolicy::AlwaysRecord,
                }],
                retention: Some(MeetingRetention::Forever),
                ..MeetingSettings::default()
            },
            ..AppSettings::default()
        };

        settings.labs.live_text = true;
        settings.labs.appearance = true;

        #[cfg(hex_capture)]
        {
            settings.capture.routing = scrawl_capture::RouterConfig {
                smart_routing: false,
                ..Default::default()
            }
            .into();
        }

        #[cfg(target_os = "macos")]
        {
            use crate::app_settings::{HotkeyBinding, HotkeyModifiers, ModifierSide};

            settings.dictation_hotkey = HotkeyBinding {
                modifiers: HotkeyModifiers {
                    command: Some(ModifierSide::Right),
                    ..Default::default()
                },
                key: None,
            };
            settings.show_dock_icon = false;
            settings.labs.smart_spacing = true;
            settings.labs.notch_indicator = true;
            settings.screenshots.record_hotkey = None;
            settings.screenshots.scale_to_1x = true;
            settings.screenshots.frame_rate = 30;
        }

        settings
    }
}

#[cfg(target_os = "macos")]
impl AppSettings {
    /// Register the installed app on its first launch. macOS owns the login
    /// item's state after that, including approval and changes in Settings.
    pub(crate) fn set_up_glo_login_item(&mut self) {
        if crate::app_paths::is_macos_test_build()
            || crate::app_paths::support_override().is_some()
            || crate::desktop::onboarding::completion_recorded()
            || !std::env::current_exe().is_ok_and(|executable| {
                !executable.starts_with("/Volumes")
                    && !executable
                        .components()
                        .any(|part| part.as_os_str() == "AppTranslocation")
                    && executable
                        .ancestors()
                        .nth(3)
                        .and_then(std::path::Path::extension)
                        .is_some_and(|extension| extension == "app")
            })
        {
            return;
        }

        match self.persist_fresh_profile() {
            Ok(true) => {
                if let Err(error) = std::thread::Builder::new()
                    .name("glo-login-item".into())
                    .spawn(|| {
                        if let Err(error) = crate::desktop::login_item::set_now(Some(true)) {
                            tracing::warn!(%error, "could not enable launch at login");
                        }
                    })
                {
                    tracing::warn!(%error, "could not start login item setup");
                }
            }
            Ok(false) => {}
            Err(error) => tracing::warn!(%error, "could not save the fresh settings profile"),
        }
    }

    /// Save the initial profile before one-time install setup. A profile
    /// created since launch takes precedence.
    pub(super) fn persist_fresh_profile(&mut self) -> color_eyre::Result<bool> {
        use super::{Policy, WRITER, stamp};

        if !self.source.writable || self.source.file_stamp.is_some() {
            return Ok(false);
        }
        let Some(path) = self.source.path.clone() else {
            return Ok(false);
        };
        let mut revision = WRITER.lock().unwrap_or_else(|error| error.into_inner());
        match std::fs::symlink_metadata(&path) {
            Ok(_) => return Ok(false),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
        self.write_locked(&path, Policy::current())?;
        stamp(self, &path, true, &mut revision);
        Ok(true)
    }
}
