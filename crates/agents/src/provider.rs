//! The model providers and the end of a run (ST-251 RG-1, 7, 8). Pure: no store, no tool.
//! Rules: `.ctdd/stories/ST-251/01_sheet.md`.

/// The tool a model runs on (RG-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    ClaudeCode,
    Vibe,
}

impl Provider {
    /// The word of the provider in a session record (`claude` or `vibe`, RG-2).
    pub fn as_str(self) -> &'static str {
        match self {
            Provider::ClaudeCode => "claude",
            Provider::Vibe => "vibe",
        }
    }
}

/// The provider of a model: `Vibe` for a model that starts with `mistral-`, else `ClaudeCode`
/// (RG-1).
pub fn provider_of(model: &str) -> Provider {
    if model.starts_with("mistral-") {
        Provider::Vibe
    } else {
        Provider::ClaudeCode
    }
}

/// How a run ended (RG-7), read from the lease and the run's `export.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunEnd {
    Working,
    Finished,
    Interrupted,
    Budget,
    Quota,
    Failed,
    Undetermined,
}

impl RunEnd {
    /// The lower-case word of the end (RG-7), as the observation and the report spell it.
    pub fn as_str(self) -> &'static str {
        match self {
            RunEnd::Working => "working",
            RunEnd::Finished => "finished",
            RunEnd::Interrupted => "interrupted",
            RunEnd::Budget => "budget",
            RunEnd::Quota => "quota",
            RunEnd::Failed => "failed",
            RunEnd::Undetermined => "undetermined",
        }
    }
}

/// The consumption of the runs of a session (RG-8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tokens {
    pub input: u64,
    pub output: u64,
    pub cached: u64,
}

/// What a launcher reports of a session (RG-8). Absent facts stay `None`, never 0.
#[derive(Debug, Clone, PartialEq)]
pub struct RunReport {
    pub end: RunEnd,
    /// The export's error message, else its stop reason, else empty.
    pub detail: String,
    /// The last run's last assistant message of the run log.
    pub answer: String,
    /// The export's `config.active_model`, else the model the launch asked for.
    pub model: String,
    /// How many runs the session has had.
    pub runs: u32,
    pub tokens: Option<Tokens>,
    pub cost_usd: Option<f64>,
    /// Summed over the runs, from their `started_at`/`ended_at`.
    pub ran_ms: Option<u64>,
    /// The warnings that start with `Tool call denied`, in run order (RG-8).
    pub denied: Vec<String>,
}

/// The end of a run whose lease is free, from the export's outcome word and error code: the
/// RG-7 rows after the lease. The adapter calls it only when the export is readable and of the
/// same session, and passes an unknown word when a `finished` export has a non-zero exit code.
pub fn end_of(outcome: &str, error_code: Option<&str>) -> RunEnd {
    // RG-7: the quota row precedes every other row, whatever the outcome word.
    if matches!(error_code, Some("usage_limit" | "model_billing_denied")) {
        return RunEnd::Quota;
    }
    match outcome {
        "finished" if error_code.is_none() => RunEnd::Finished,
        "terminated" | "aborted" => RunEnd::Interrupted,
        "turn_limit" | "token_limit" | "price_limit" | "deadline" | "length" => RunEnd::Budget,
        "usage_error" | "config_error" | "infrastructure_failure" | "refusal" => RunEnd::Failed,
        _ => RunEnd::Undetermined,
    }
}

/// The figures of a session kept in its record (ST-253 RG-253-2): what a report gives when
/// its run has ended. Each fact is absent when the report gives none, never 0; an old record
/// decodes with all absent.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Figures {
    pub runs: Option<u32>,
    pub input: Option<u64>,
    pub cached: Option<u64>,
    pub output: Option<u64>,
    pub cost_usd: Option<f64>,
    pub ran_ms: Option<u64>,
}

impl Figures {
    /// The fields of the session record (RG-253-2): absent facts are absent, never 0.
    pub fn fields(&self) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();
        let num = |v: Option<u64>| v.map(|n| n.to_string());
        if let Some(r) = self.runs {
            out.push(("runs", r.to_string()));
        }
        for (k, v) in [
            ("input", num(self.input)),
            ("cached", num(self.cached)),
            ("output", num(self.output)),
            ("ran_ms", num(self.ran_ms)),
        ] {
            if let Some(v) = v {
                out.push((k, v));
            }
        }
        if let Some(c) = self.cost_usd {
            out.push(("cost_usd", format!("{c}")));
        }
        out
    }

    /// From the record's texts; an absent or unparsable field reads as absent (RG-253-2).
    pub fn of_texts(get: impl Fn(&str) -> Option<String>) -> Self {
        let num = |k: &str| get(k).and_then(|t| t.parse::<u64>().ok());
        Self {
            runs: get("runs").and_then(|t| t.parse::<u32>().ok()),
            input: num("input"),
            cached: num("cached"),
            output: num("output"),
            cost_usd: get("cost_usd").and_then(|t| t.parse::<f64>().ok()),
            ran_ms: num("ran_ms"),
        }
    }
}

/// What a report gives to keep in the session record (RG-253-2): `None` while the run works
/// or the report is unread; a later ended run overwrites the figures with its own sums.
/// Stub: the coder reads the report; `None` is returned whatever the report.
pub fn figures_of(r: &RunReport) -> Option<Figures> {
    let _ = r;
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(end: RunEnd) -> RunReport {
        RunReport {
            end,
            detail: String::new(),
            answer: String::new(),
            model: String::new(),
            runs: 3,
            tokens: Some(Tokens {
                input: 100,
                output: 20,
                cached: 60,
            }),
            cost_usd: Some(0.5),
            ran_ms: Some(5000),
            denied: Vec::new(),
        }
    }

    // CTDD: RG-253-2
    #[test]
    fn an_ended_report_gives_its_figures_a_working_one_nothing() {
        // red against the stub: no report gives figures yet
        let f = figures_of(&report(RunEnd::Finished)).expect("an ended run gives figures");
        assert_eq!(
            f,
            Figures {
                runs: Some(3),
                input: Some(100),
                cached: Some(60),
                output: Some(20),
                cost_usd: Some(0.5),
                ran_ms: Some(5000),
            }
        );
        for end in [
            RunEnd::Interrupted,
            RunEnd::Budget,
            RunEnd::Quota,
            RunEnd::Failed,
            RunEnd::Undetermined,
        ] {
            assert!(figures_of(&report(end)).is_some(), "{end:?}");
        }
        assert_eq!(figures_of(&report(RunEnd::Working)), None);
    }

    // CTDD: RG-253-2
    #[test]
    fn absent_facts_stay_absent_never_zero() {
        // red against the stub: no report gives figures yet
        let mut r = report(RunEnd::Finished);
        r.tokens = None;
        r.cost_usd = None;
        r.ran_ms = None;
        let f = figures_of(&r).expect("an ended run gives figures");
        assert_eq!(
            f,
            Figures {
                runs: Some(3),
                input: None,
                cached: None,
                output: None,
                cost_usd: None,
                ran_ms: None,
            }
        );
        // the fields of the record carry only what is present
        let fields = f.fields();
        assert_eq!(
            fields,
            vec![("runs", "3".to_string())],
            "absent facts are absent, never 0: {fields:?}"
        );
    }

    /// Green against the stub: the record encoding roundtrips (RG-253-2 plumbing).
    #[test]
    fn figures_roundtrip_through_the_record_fields() {
        let f = Figures {
            runs: Some(2),
            input: Some(10),
            cached: Some(4),
            output: Some(6),
            cost_usd: Some(0.25),
            ran_ms: Some(1000),
        };
        let fields = f.fields();
        let get = |k: &str| {
            fields
                .iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| v.clone())
        };
        assert_eq!(Figures::of_texts(get), f);
        // an old record, without the fields, decodes with all absent
        let empty = Figures::of_texts(|_| None);
        assert_eq!(empty, Figures::default());
        assert!(empty.fields().is_empty());
    }

    #[test]
    fn provider_of_models() {
        assert_eq!(provider_of("mistral-5-0-nano"), Provider::Vibe);
        assert_eq!(provider_of("mistral-"), Provider::Vibe);
        assert_eq!(provider_of("mistral"), Provider::ClaudeCode);
        assert_eq!(provider_of("Mistral-large"), Provider::ClaudeCode);
        assert_eq!(provider_of("claude-sonnet-4"), Provider::ClaudeCode);
        assert_eq!(provider_of(""), Provider::ClaudeCode);
    }

    #[test]
    fn provider_words() {
        assert_eq!(Provider::ClaudeCode.as_str(), "claude");
        assert_eq!(Provider::Vibe.as_str(), "vibe");
    }

    #[test]
    fn run_end_words() {
        assert_eq!(RunEnd::Working.as_str(), "working");
        assert_eq!(RunEnd::Finished.as_str(), "finished");
        assert_eq!(RunEnd::Interrupted.as_str(), "interrupted");
        assert_eq!(RunEnd::Budget.as_str(), "budget");
        assert_eq!(RunEnd::Quota.as_str(), "quota");
        assert_eq!(RunEnd::Failed.as_str(), "failed");
        assert_eq!(RunEnd::Undetermined.as_str(), "undetermined");
    }

    #[test]
    fn end_of_the_rg7_rows() {
        // finished, exit 0, no error (the adapter checks the exit code and the session)
        assert_eq!(end_of("finished", None), RunEnd::Finished);
        // a finished export with an error code is not the clean finish
        assert_eq!(end_of("finished", Some("usage_limit")), RunEnd::Quota);
        assert_eq!(end_of("finished", Some("boom")), RunEnd::Undetermined);
        // stopped by Anvil, terminated, aborted
        assert_eq!(end_of("terminated", None), RunEnd::Interrupted);
        assert_eq!(end_of("aborted", None), RunEnd::Interrupted);
        // budget words
        for word in [
            "turn_limit",
            "token_limit",
            "price_limit",
            "deadline",
            "length",
        ] {
            assert_eq!(end_of(word, None), RunEnd::Budget, "{word}");
        }
        // any other end with a quota error code; the quota row precedes the failed row
        assert_eq!(end_of("error", Some("usage_limit")), RunEnd::Quota);
        assert_eq!(end_of("error", Some("model_billing_denied")), RunEnd::Quota);
        assert_eq!(end_of("usage_error", Some("usage_limit")), RunEnd::Quota);
        assert_eq!(
            end_of("infrastructure_failure", Some("usage_limit")),
            RunEnd::Quota
        );
        // failed words, without a quota code
        for word in [
            "usage_error",
            "config_error",
            "infrastructure_failure",
            "refusal",
        ] {
            assert_eq!(end_of(word, None), RunEnd::Failed, "{word}");
        }
        // an unknown word
        assert_eq!(end_of("error", None), RunEnd::Undetermined);
        assert_eq!(end_of("mystery", None), RunEnd::Undetermined);
        assert_eq!(end_of("", None), RunEnd::Undetermined);
    }
}
