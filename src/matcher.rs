pub(crate) trait Matcher {
    fn is_match(&self, haystack: &[u8]) -> bool;
}

pub(crate) struct RustRegexMatcher {
    regex: regex::bytes::Regex,
}

impl RustRegexMatcher {
    pub(crate) fn new(pattern: &str) -> Result<Self, regex::Error> {
        let regex = regex::bytes::Regex::new(pattern)?;
        Ok(Self { regex })
    }
}

impl Matcher for RustRegexMatcher {
    fn is_match(&self, haystack: &[u8]) -> bool {
        self.regex.is_match(haystack)
    }
}
