//! Localized messages for the shortcut. A resource-only first press never
//! grants audio access or permission to insert.
#[derive(serde::Deserialize)]
pub(crate) struct DictationSetup {
    pub source: String,
    pub preparing: String,
    pub cancel: String,
    pub ready: String,
    pub failed: String,
}

impl DictationSetup {
    pub fn validate(&self) -> Result<(), String> {
        if [&self.source, &self.preparing, &self.cancel, &self.ready, &self.failed]
            .iter()
            .any(|s| s.trim().is_empty() || s.len() > 1024 || s.contains('\0'))
        {
            return Err("live_overlay_unavailable".into());
        }
        Ok(())
    }
}

// Only presentation strings cross this boundary. The native one-shot
// delivery verdict determines which (if any) may replace the preview.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DictationFeedback {
    not_inserted: String,
    unconfirmed: String,
    no_speech: String,
}

impl DictationFeedback {
    pub(crate) fn validate(&self) -> Result<(), String> {
        for text in [&self.not_inserted, &self.unconfirmed, &self.no_speech] {
            if text.trim().is_empty() || text.len() > 1024 || text.chars().any(char::is_control) {
                return Err("live_overlay_unavailable".into());
            }
        }
        Ok(())
    }

    pub(crate) fn notice(&self, outcome: &str, no_speech: bool) -> Option<&str> {
        match outcome {
            "inserted" | "cancelled" => None,
            "delivery-unconfirmed" => Some(&self.unconfirmed),
            "not-inserted" if no_speech => Some(&self.no_speech),
            _ => Some(&self.not_inserted),
        }
    }
}
