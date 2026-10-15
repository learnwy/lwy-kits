//! The admission gate a client shares with its redirect policy.

use std::sync::Arc;

use reqwest::Url;

use crate::egress::{EgressHook, Purpose};
use crate::error::HttpError;
use crate::policy::Redirects;

/// A client's purpose and hook: admits request targets and redirect hops.
#[derive(Clone)]
pub(crate) struct Gate {
    purpose: Purpose,
    hook: Arc<dyn EgressHook>,
}

impl Gate {
    pub(crate) fn new(purpose: Purpose, hook: Arc<dyn EgressHook>) -> Self {
        Self { purpose, hook }
    }

    pub(crate) fn purpose(&self) -> Purpose {
        self.purpose
    }

    /// Parse `url` and admit it, or refuse it with a typed error.
    pub(crate) fn admit(&self, url: &str) -> Result<Url, HttpError> {
        let url = Url::parse(url).map_err(|_| HttpError::InvalidUrl)?;
        self.check(&url)?;
        Ok(url)
    }

    fn check(&self, url: &Url) -> Result<(), HttpError> {
        if self.hook.admits(self.purpose, url) {
            Ok(())
        } else {
            Err(HttpError::Refused {
                purpose: self.purpose.name(),
                host: url.host_str().unwrap_or_default().to_string(),
            })
        }
    }

    /// The reqwest redirect policy: never follow, or follow admitted hops up to a limit.
    pub(crate) fn redirect_policy(&self, redirects: Redirects) -> reqwest::redirect::Policy {
        match redirects {
            Redirects::None => reqwest::redirect::Policy::none(),
            Redirects::Limited(max) => {
                let gate = self.clone();
                reqwest::redirect::Policy::custom(move |attempt| {
                    if attempt.previous().len() > max {
                        return attempt.error("too many redirects");
                    }
                    match gate.check(attempt.url()) {
                        Ok(()) => attempt.follow(),
                        Err(refused) => attempt.error(refused),
                    }
                })
            }
        }
    }
}
