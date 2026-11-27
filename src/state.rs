use crate::config::Provider;
use crate::llm::GrammarResult;

/// Coordinates grammar request lifecycle, caching, stale-response rejection,
/// and retry-on-reopen after error (mirroring and improving the original Electron behavior).
#[derive(Debug, Default)]
pub struct GrammarCoordinator {
    pub last_text: String,
    pub last_provider: Option<Provider>,
    pub last_model: String,
    pub last_corrected: String,
    pub last_improved: String,
    pub last_request_was_error: bool,
    pub request_id: u64,
}

impl GrammarCoordinator {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns `true` if a new LLM call should be triggered for `(text, provider, model)`.
    /// Retries if the previous request failed, or if text/provider/model changed.
    pub fn should_fetch(&self, text: &str, provider: Provider, model: &str) -> bool {
        self.last_request_was_error
            || self.last_text != text
            || self.last_provider != Some(provider)
            || self.last_model != model
    }

    /// Begins a new request, clearing `last_request_was_error` and bumping `request_id`.
    pub fn begin_request(&mut self, text: &str, provider: Provider, model: &str) -> u64 {
        self.last_text = text.to_string();
        self.last_provider = Some(provider);
        self.last_model = model.to_string();
        self.last_request_was_error = false;
        self.last_corrected.clear();
        self.last_improved.clear();
        self.request_id += 1;
        self.request_id
    }

    /// Applies a successful result if `request_id` matches the latest request.
    /// Returns `true` if applied, `false` if ignored as stale.
    pub fn apply_success(&mut self, request_id: u64, result: GrammarResult) -> bool {
        if request_id != self.request_id {
            return false;
        }
        self.last_corrected = result.corrected;
        self.last_improved = result.improved;
        self.last_request_was_error = false;
        true
    }

    /// Marks the request as failed if `request_id` matches the latest request.
    /// Returns `true` if applied, `false` if ignored as stale.
    pub fn apply_error(&mut self, request_id: u64) -> bool {
        if request_id != self.request_id {
            return false;
        }
        self.last_corrected.clear();
        self.last_improved.clear();
        self.last_request_was_error = true;
        true
    }

    /// Resets all cached state (used by "Reset Main Window").
    pub fn reset(&mut self) {
        self.last_text.clear();
        self.last_provider = None;
        self.last_model.clear();
        self.last_corrected.clear();
        self.last_improved.clear();
        self.last_request_was_error = false;
        self.request_id += 1; // invalidates any in-flight request
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caches_identical_request_when_previous_succeeded() {
        let mut coord = GrammarCoordinator::new();
        assert!(coord.should_fetch("he go", Provider::Gemini, "gemini-2.5-flash"));

        let id = coord.begin_request("he go", Provider::Gemini, "gemini-2.5-flash");
        assert!(coord.apply_success(
            id,
            GrammarResult {
                corrected: "He goes.".into(),
                improved: "He is going.".into(),
            }
        ));

        assert!(!coord.last_request_was_error);
        assert!(!coord.should_fetch("he go", Provider::Gemini, "gemini-2.5-flash"));
    }

    #[test]
    fn retries_identical_text_after_error() {
        let mut coord = GrammarCoordinator::new();
        let id1 = coord.begin_request("incorrect text", Provider::Gemini, "gemini-2.5-flash");
        assert!(coord.apply_error(id1));
        assert!(coord.last_request_was_error);

        // Identical text must trigger retry because previous attempt errored
        assert!(coord.should_fetch("incorrect text", Provider::Gemini, "gemini-2.5-flash"));

        let id2 = coord.begin_request("incorrect text", Provider::Gemini, "gemini-2.5-flash");
        assert!(!coord.last_request_was_error);
        assert!(coord.apply_success(
            id2,
            GrammarResult {
                corrected: "Corrected text".into(),
                improved: "Improved text".into(),
            }
        ));
        assert_eq!(coord.last_corrected, "Corrected text");
        assert_eq!(coord.last_improved, "Improved text");
    }

    #[test]
    fn invalidates_cache_when_model_or_provider_changes() {
        let mut coord = GrammarCoordinator::new();
        let id = coord.begin_request("same text", Provider::Gemini, "gemini-2.5-flash");
        coord.apply_success(
            id,
            GrammarResult {
                corrected: "A".into(),
                improved: "B".into(),
            },
        );

        // Changing model must re-fetch even for identical text
        assert!(coord.should_fetch("same text", Provider::Gemini, "gemini-2.5-pro"));
        // Changing provider must re-fetch
        assert!(coord.should_fetch("same text", Provider::OpenRouter, "google/gemini-2.5-flash"));
    }

    #[test]
    fn ignores_stale_responses() {
        let mut coord = GrammarCoordinator::new();
        let id1 = coord.begin_request("first", Provider::Gemini, "gemini-2.5-flash");
        let id2 = coord.begin_request("second", Provider::Gemini, "gemini-2.5-flash");

        assert!(!coord.apply_success(
            id1,
            GrammarResult {
                corrected: "stale".into(),
                improved: "stale".into(),
            }
        ));
        assert!(coord.last_corrected.is_empty());

        assert!(coord.apply_success(
            id2,
            GrammarResult {
                corrected: "fresh".into(),
                improved: "fresh2".into(),
            }
        ));
        assert_eq!(coord.last_corrected, "fresh");
    }
}
