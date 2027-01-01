//! Diagnostics shared by the parser, the checker and the linter.

use serde::Serialize;

use crate::source::{LineIndex, Range, Span};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
    Info,
    Hint,
}

/// A text replacement: `span` becomes `text`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Edit {
    pub span: Span,
    pub text: String,
}

/// An automatic fix attached to a diagnostic.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Fix {
    pub message: String,
    pub edits: Vec<Edit>,
}

/// A problem in a document.
///
/// `code` is `BBX1xx` for syntax, `BBX2xx` for checks and the rule name
/// (`img-alt`, …) for lint rules.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    pub code: &'static str,
    pub severity: Severity,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    pub span: Span,
    pub range: Range,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<Fix>,
    /// The component library it is in (a key of `components`), when it is
    /// not in the document itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
}

impl Diagnostic {
    pub fn new(code: &'static str, severity: Severity, span: Span, message: impl Into<String>) -> Self {
        Self {
            code,
            severity,
            message: message.into(),
            hint: None,
            span,
            range: Range::default(),
            fix: None,
            file: None,
        }
    }

    pub fn error(code: &'static str, span: Span, message: impl Into<String>) -> Self {
        Self::new(code, Severity::Error, span, message)
    }

    pub fn warning(code: &'static str, span: Span, message: impl Into<String>) -> Self {
        Self::new(code, Severity::Warning, span, message)
    }

    #[must_use]
    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    #[must_use]
    pub fn with_hint_opt(mut self, hint: Option<String>) -> Self {
        self.hint = hint;
        self
    }

    #[must_use]
    pub fn with_fix(mut self, message: impl Into<String>, edits: Vec<Edit>) -> Self {
        self.fix = Some(Fix {
            message: message.into(),
            edits,
        });
        self
    }

    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }
}

impl std::fmt::Display for Diagnostic {
    /// `3:14 error BBX202: message (hint)`
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let severity = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
            Severity::Hint => "hint",
        };
        if let Some(file) = &self.file {
            write!(f, "{file}:")?;
        }
        write!(
            f,
            "{}:{} {severity} {}: {}",
            self.range.start.line, self.range.start.column, self.code, self.message
        )?;
        if let Some(hint) = &self.hint {
            write!(f, " ({hint})")?;
        }
        Ok(())
    }
}

/// Syntax and check codes.
pub mod codes {
    pub const UNTERMINATED_STRING: &str = "BBX101";
    pub const UNTERMINATED_VALUE: &str = "BBX102";
    pub const INVALID_EXPRESSION: &str = "BBX103";
    pub const UNCLOSED_TAG: &str = "BBX104";
    pub const UNMATCHED_CLOSE: &str = "BBX105";
    pub const MALFORMED_ATTRIBUTE: &str = "BBX106";
    pub const UNTERMINATED_COMMENT: &str = "BBX107";
    pub const MISPLACED_DIRECTIVE: &str = "BBX108";
    pub const MISSING_EXPRESSION: &str = "BBX109";
    pub const TOO_DEEP: &str = "BBX110";
    pub const UNTERMINATED_TAG: &str = "BBX111";
    pub const DUPLICATE_ATTRIBUTE: &str = "BBX112";

    pub const UNKNOWN_TAG: &str = "BBX201";
    pub const UNKNOWN_ATTRIBUTE: &str = "BBX202";
    pub const INVALID_VALUE: &str = "BBX203";
    pub const UNSAFE_URL: &str = "BBX204";
    pub const MISSING_ATTRIBUTE: &str = "BBX205";
    pub const MISPLACED_TAG: &str = "BBX206";
    pub const UNKNOWN_ACTION: &str = "BBX207";
    pub const STATIC_ONLY: &str = "BBX208";
    pub const UNKNOWN_VALUE: &str = "BBX209";

    pub const INVALID_COMPONENT: &str = "BBX301";
    pub const DUPLICATE_COMPONENT: &str = "BBX302";
    pub const RECURSIVE_COMPONENT: &str = "BBX303";
    pub const NOT_A_PROP: &str = "BBX304";
    pub const COMPONENT_LIMIT: &str = "BBX305";
    pub const HOST_IN_DOCUMENT: &str = "BBX306";

    pub const INVALID_STYLE: &str = "BBX401";
    pub const UNKNOWN_STYLE: &str = "BBX402";
    pub const STYLE_IN_DOCUMENT: &str = "BBX403";
    pub const STYLE_WITHOUT_EFFECT: &str = "BBX404";
}

/// Fills `range` (line/column) for every diagnostic and sorts them by position.
pub fn locate(source: &str, diagnostics: &mut [Diagnostic]) {
    if diagnostics.is_empty() {
        return;
    }
    let index = LineIndex::new(source);
    let offsets: Vec<usize> = diagnostics
        .iter()
        .flat_map(|d| [d.span.start(), d.span.end()])
        .collect();
    let positions = index.positions(&offsets);
    for (diagnostic, pair) in diagnostics.iter_mut().zip(positions.as_chunks::<2>().0) {
        diagnostic.range = Range {
            start: pair[0],
            end: pair[1],
        };
    }
    diagnostics.sort_by_key(|d| (d.span.start, d.span.end, d.severity));
}

/// "did you mean `x`?" for the closest candidate, if it looks like a typo.
pub fn did_you_mean<'a>(input: &str, candidates: impl IntoIterator<Item = &'a str>) -> Option<String> {
    closest_match(input, candidates).map(|found| format!("did you mean `{found}`?"))
}

pub fn closest_match<'a>(input: &str, candidates: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let length = input.chars().count();
    let threshold = if length <= 3 { 1 } else { (length / 3).clamp(2, 3) };
    candidates
        .into_iter()
        .map(|candidate| (levenshtein(input, candidate), candidate))
        .filter(|(distance, _)| *distance <= threshold)
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, candidate)| candidate)
}

fn levenshtein(a: &str, b: &str) -> usize {
    // Optimal string alignment: a swap of two letters (`crad`) counts as one edit.
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut rows = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in rows.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in rows[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut best = (rows[i - 1][j] + 1)
                .min(rows[i][j - 1] + 1)
                .min(rows[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(rows[i - 2][j - 2] + 1);
            }
            rows[i][j] = best;
        }
    }
    rows[a.len()][b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggests_close_names_only() {
        let names = ["card", "button", "badge"];
        assert_eq!(closest_match("crad", names), Some("card"));
        assert_eq!(closest_match("buton", names), Some("button"));
        assert_eq!(closest_match("zzzzzz", names), None);
    }
}
