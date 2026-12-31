//! The two providers behind one `Launcher` (ST-251 RG-1): `launch` goes by `spec.model`,
//! the reference methods by the `vibe-` prefix, `read` is the union. A refused or failed
//! launch never falls back to the other tool.

use std::time::Duration;

use crate::adapters::vibe::REF_PREFIX;
use crate::launcher::{
    Capability, LaunchError, LaunchSpec, Launcher, Observation, Read, ReadError, Resumed,
};
use crate::limit::LimitFact;
use crate::provider::{Provider, RunReport, provider_of};

/// The Claude Code and Vibe launchers behind one port.
pub struct Providers<C, V> {
    pub claude: C,
    pub vibe: V,
}

impl<C: Launcher, V: Launcher> Launcher for Providers<C, V> {
    /// Claude Code's (RG-1): Vibe refuses by itself what it lacks.
    fn capabilities(&self) -> Vec<Capability> {
        self.claude.capabilities()
    }

    /// By `spec.model` (RG-1): a `mistral-` model goes to Vibe, the rest to Claude Code;
    /// never to the other tool on a refusal or a failure.
    fn launch(&self, spec: &LaunchSpec) -> Result<String, LaunchError> {
        let vibe = spec
            .model
            .as_deref()
            .is_some_and(|m| provider_of(m) == Provider::Vibe);
        if vibe {
            self.vibe.launch(spec)
        } else {
            self.claude.launch(spec)
        }
    }

    /// The union of both reads; fails when either read fails.
    fn read(&self, timeout: Duration) -> Result<Vec<Observation>, ReadError> {
        let mut seen = self.claude.read(timeout)?;
        seen.extend(self.vibe.read(timeout)?);
        Ok(seen)
    }

    /// The reference methods go by the `vibe-` prefix (RG-1).
    fn stop(&self, tool_ref: &str) -> Result<(), String> {
        if tool_ref.starts_with(REF_PREFIX) {
            self.vibe.stop(tool_ref)
        } else {
            self.claude.stop(tool_ref)
        }
    }

    fn resume(
        &self,
        reference: &str,
        message: Option<&str>,
        limits: crate::settings::RunLimits,
    ) -> Result<Resumed, LaunchError> {
        if reference.starts_with(REF_PREFIX) {
            self.vibe.resume(reference, message, limits)
        } else {
            self.claude.resume(reference, message, limits)
        }
    }

    fn effective_model(&self, tool_session: &str) -> Option<String> {
        if tool_session.starts_with(REF_PREFIX) {
            self.vibe.effective_model(tool_session)
        } else {
            self.claude.effective_model(tool_session)
        }
    }

    fn last_sign(&self, tool_session: &str) -> Option<u64> {
        if tool_session.starts_with(REF_PREFIX) {
            self.vibe.last_sign(tool_session)
        } else {
            self.claude.last_sign(tool_session)
        }
    }

    fn limit_event(&self, tool_session: &str) -> Read<Option<LimitFact>> {
        if tool_session.starts_with(REF_PREFIX) {
            self.vibe.limit_event(tool_session)
        } else {
            self.claude.limit_event(tool_session)
        }
    }

    fn report(&self, tool_ref: &str) -> Read<RunReport> {
        if tool_ref.starts_with(REF_PREFIX) {
            self.vibe.report(tool_ref)
        } else {
            self.claude.report(tool_ref)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launcher::Mode;
    use crate::provider::{RunEnd, Tokens};
    use std::sync::Mutex;

    /// A launcher that records its calls and answers canned values.
    struct Stub {
        tag: &'static str,
        calls: Mutex<Vec<String>>,
        mode: Mode,
        read_error: Option<ReadError>,
    }

    impl Stub {
        fn new(tag: &'static str) -> Self {
            Stub {
                tag,
                calls: Mutex::new(Vec::new()),
                mode: Mode::Accept,
                read_error: None,
            }
        }

        fn calls(&self) -> Vec<String> {
            self.calls.lock().unwrap().clone()
        }

        fn record(&self, what: String) {
            self.calls.lock().unwrap().push(what);
        }
    }

    impl Launcher for Stub {
        fn capabilities(&self) -> Vec<Capability> {
            self.record(format!("{} capabilities", self.tag));
            vec![Capability::Launch]
        }

        fn launch(&self, spec: &LaunchSpec) -> Result<String, LaunchError> {
            self.record(format!("{} launch {}", self.tag, spec.name));
            match &self.mode {
                Mode::Accept => Ok(format!("{}-ref", self.tag)),
                Mode::Refuse(why) => Err(LaunchError::Refused(why.clone())),
                Mode::Untrusted => Err(LaunchError::Untrusted),
            }
        }

        fn read(&self, _timeout: Duration) -> Result<Vec<Observation>, ReadError> {
            self.record(format!("{} read", self.tag));
            match &self.read_error {
                Some(e) => Err(e.clone()),
                None => Ok(vec![Observation {
                    tool_ref: format!("{}-ref", self.tag),
                    ..Observation::default()
                }]),
            }
        }

        fn stop(&self, tool_ref: &str) -> Result<(), String> {
            self.record(format!("{} stop {tool_ref}", self.tag));
            Ok(())
        }

        fn resume(
            &self,
            reference: &str,
            message: Option<&str>,
            limits: crate::settings::RunLimits,
        ) -> Result<Resumed, LaunchError> {
            let _ = limits;
            self.record(format!("{} resume {reference} {message:?}", self.tag));
            Ok(Resumed {
                tool_ref: reference.into(),
                copy: false,
            })
        }

        fn effective_model(&self, tool_session: &str) -> Option<String> {
            self.record(format!("{} effective_model {tool_session}", self.tag));
            Some(format!("model-of-{tool_session}"))
        }

        fn last_sign(&self, tool_session: &str) -> Option<u64> {
            self.record(format!("{} last_sign {tool_session}", self.tag));
            Some(7)
        }

        fn limit_event(&self, tool_session: &str) -> Read<Option<LimitFact>> {
            self.record(format!("{} limit_event {tool_session}", self.tag));
            Read::Seen(None)
        }

        fn report(&self, tool_ref: &str) -> Read<RunReport> {
            self.record(format!("{} report {tool_ref}", self.tag));
            Read::Seen(RunReport {
                end: RunEnd::Finished,
                detail: self.tag.into(),
                answer: String::new(),
                model: String::new(),
                runs: 1,
                tokens: Some(Tokens {
                    input: 1,
                    output: 2,
                    cached: 3,
                }),
                cost_usd: None,
                ran_ms: None,
                denied: Vec::new(),
            })
        }
    }

    fn spec(model: Option<&str>) -> LaunchSpec {
        LaunchSpec {
            name: "an-s-1".into(),
            model: model.map(String::from),
            ..LaunchSpec::default()
        }
    }

    #[test]
    fn launch_goes_by_the_model() {
        let p = Providers {
            claude: Stub::new("claude"),
            vibe: Stub::new("vibe"),
        };
        assert_eq!(
            p.launch(&spec(Some("mistral-5-0-nano"))),
            Ok("vibe-ref".into())
        );
        assert_eq!(
            p.launch(&spec(Some("claude-sonnet"))),
            Ok("claude-ref".into())
        );
        assert_eq!(p.launch(&spec(None)), Ok("claude-ref".into()));
        assert_eq!(p.vibe.calls(), ["vibe launch an-s-1"].map(String::from));
        assert_eq!(
            p.claude.calls(),
            ["claude launch an-s-1", "claude launch an-s-1"].map(String::from)
        );
    }

    #[test]
    fn a_failed_vibe_launch_never_reaches_claude() {
        let p = Providers {
            claude: Stub::new("claude"),
            vibe: Stub {
                mode: Mode::Refuse("no vibe".into()),
                ..Stub::new("vibe")
            },
        };
        assert_eq!(
            p.launch(&spec(Some("mistral-x"))),
            Err(LaunchError::Refused("no vibe".into()))
        );
        assert!(p.claude.calls().is_empty(), "{:?}", p.claude.calls());
    }

    #[test]
    fn read_is_the_union_and_fails_when_either_fails() {
        let p = Providers {
            claude: Stub::new("claude"),
            vibe: Stub::new("vibe"),
        };
        let seen = p.read(Duration::ZERO).unwrap();
        let refs: Vec<&str> = seen.iter().map(|o| o.tool_ref.as_str()).collect();
        assert_eq!(refs, ["claude-ref", "vibe-ref"]);

        let p = Providers {
            claude: Stub {
                read_error: Some(ReadError::Failed("claude down".into())),
                ..Stub::new("claude")
            },
            vibe: Stub::new("vibe"),
        };
        assert_eq!(
            p.read(Duration::ZERO),
            Err(ReadError::Failed("claude down".into()))
        );

        let p = Providers {
            claude: Stub::new("claude"),
            vibe: Stub {
                read_error: Some(ReadError::Timeout),
                ..Stub::new("vibe")
            },
        };
        assert_eq!(p.read(Duration::ZERO), Err(ReadError::Timeout));
    }

    #[test]
    fn the_reference_methods_go_by_the_prefix() {
        let p = Providers {
            claude: Stub::new("claude"),
            vibe: Stub::new("vibe"),
        };
        p.stop("vibe-s-1").unwrap();
        p.stop("sim-1").unwrap();
        p.resume("vibe-s-1", Some("go"), Default::default())
            .unwrap();
        p.resume("sim-1", None, Default::default()).unwrap();
        assert_eq!(
            p.effective_model("vibe-s-1"),
            Some("model-of-vibe-s-1".into())
        );
        assert_eq!(p.effective_model("sim-1"), Some("model-of-sim-1".into()));
        assert_eq!(p.last_sign("vibe-s-1"), Some(7));
        assert_eq!(p.last_sign("sim-1"), Some(7));
        assert_eq!(p.limit_event("vibe-s-1"), Read::Seen(None));
        assert_eq!(p.limit_event("sim-1"), Read::Seen(None));
        match p.report("vibe-s-1") {
            Read::Seen(r) => assert_eq!(r.detail, "vibe"),
            other => panic!("expected Seen, got {other:?}"),
        }
        match p.report("sim-1") {
            Read::Seen(r) => assert_eq!(r.detail, "claude"),
            other => panic!("expected Seen, got {other:?}"),
        }
        assert_eq!(
            p.vibe.calls(),
            [
                "vibe stop vibe-s-1",
                "vibe resume vibe-s-1 Some(\"go\")",
                "vibe effective_model vibe-s-1",
                "vibe last_sign vibe-s-1",
                "vibe limit_event vibe-s-1",
                "vibe report vibe-s-1",
            ]
            .map(String::from)
        );
        assert_eq!(
            p.claude.calls(),
            [
                "claude stop sim-1",
                "claude resume sim-1 None",
                "claude effective_model sim-1",
                "claude last_sign sim-1",
                "claude limit_event sim-1",
                "claude report sim-1",
            ]
            .map(String::from)
        );
    }

    #[test]
    fn capabilities_are_claude_codes() {
        let p = Providers {
            claude: Stub::new("claude"),
            vibe: Stub::new("vibe"),
        };
        assert_eq!(p.capabilities(), vec![Capability::Launch]);
        assert_eq!(p.claude.calls(), ["claude capabilities"].map(String::from));
        assert!(p.vibe.calls().is_empty(), "{:?}", p.vibe.calls());
    }
}
