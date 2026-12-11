//! What the Rust, Python and Go rules for finished work share. They match the JavaScript rules in
//! plugin/rules: no-placeholder-implementation, no-tautological-assertion and no-test-env-branch.

use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("valid regex")
}

/// Comments that stand in for code: "... rest of the code", "existing methods unchanged" and
/// "your logic here".
static ELISIONS: LazyLock<[Regex; 3]> = LazyLock::new(|| {
    let code = "(?:code|file|implementation|functions?|components?|class|logic|methods?|handlers?|routes?|tests?|cases|config|imports|exports|styles?|types)";
    let elided =
        format!("(?:(?:the )?rest of (?:the |your )?{code}|(?:existing|previous|original|other|remaining) {code})");
    // The dots tell "... original file unchanged" from a fact about a file.
    let left_out = elided.replace("existing|previous|original|other|remaining", "existing|remaining");
    let unchanged = "(?:(?:remains?|stays?|is|are) )?(?:the same|unchanged|as is|as before|(?:goes? )?here|omitted(?: for brevity)?|for brevity)";
    [
        regex(&format!(r"(?i)^(?:\.{{3}}|…) ?\(?{elided}(?: {unchanged})?[ .…)]*$")),
        regex(&format!(r"(?i)^{left_out} {unchanged}[ .…)]*$")),
        regex(
            r"(?i)^(?:todo:? )?(?:add |insert |put |write )?your (?:own )?(?:code|logic|implementation) (?:goes )?here\b",
        ),
    ]
});

/// A TODO has to name the missing work: an empty function can have an unrelated one.
static UNFINISHED: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r"(?i)\b(?:todo|fixme)\b.{0,20}\b(?:implement|add|write|finish|complete)\b|^todo\W*$|\b(?:not (?:yet )?implemented|implement (?:this|me|later)|placeholder|needs? (?:an )?implementation|in a real (?:app|application|implementation|system|world))\b",
    )
});

static NOT_IMPLEMENTED: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r"(?i)^(?:(?:method|function|feature|this) )?(?:is )?(?:not (?:yet )?implemented|unimplemented|todo|implement me)\b",
    )
});
static FOR_SUBCLASSES: LazyLock<Regex> = LazyLock::new(|| regex(r"(?i)\b(?:subclass|overrid|derived)"));

static STRING: LazyLock<Regex> = LazyLock::new(|| regex("\"([^\"]*)\"|'([^']*)'|`([^`]*)`"));

/// Directories and names of files that support tests, demos or tools, rather than ship.
static SUPPORT_FILE: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r"(?i)(?:^|/)(?:__\w+__|tests?|specs?|e2e|mocks?|fixtures?|testing|test[-_]?(?:utils?|helpers?|data)|seeds?|examples?|demos?|playground|sandbox|benches)/|(?:^|/)(?:test_[^/]*|[^/]*_tests?|tests?|conftest|seeds?)\.(?:py|go|rs)$",
    )
});

pub fn is_support_file(path: &str) -> bool {
    SUPPORT_FILE.is_match(path)
}

/// A comment's words, without its markers.
fn words(comment: &str) -> String {
    comment
        .lines()
        .flat_map(|line| line.trim().trim_start_matches(['/', '#', '*', '!']).split_whitespace())
        .filter(|word| *word != "*/")
        .collect::<Vec<_>>()
        .join(" ")
}

/// Whether a comment stands in for code that is missing.
pub fn is_elision(comment: &str) -> bool {
    let words = words(comment);
    ELISIONS.iter().any(|pattern| pattern.is_match(&words))
}

/// Whether a comment says the code beside it is unfinished.
pub fn says_unfinished(comment: &str) -> bool {
    UNFINISHED.is_match(&words(comment))
}

/// Whether the first string in a `raise`, `panic` or returned error says the code isn't written.
/// None if there is no string.
pub fn says_not_implemented(statement: &str) -> Option<bool> {
    let caps = STRING.captures(statement)?;
    let message = caps.iter().skip(1).flatten().next().map_or("", |m| m.as_str());
    Some(NOT_IMPLEMENTED.is_match(message) && !FOR_SUBCLASSES.is_match(message))
}

/// The value of an expression made only of literals. Rust, Python and Go spell arithmetic the
/// same way, so Rust's parser reads all three.
#[derive(Debug, PartialEq)]
enum Constant {
    Nil,
    Bool(bool),
    Int(i128),
    /// In single quotes. In Go and Rust that is a character, which no string equals.
    Char(String),
    Text(String),
}

fn constant(text: &str) -> Option<Constant> {
    match text {
        "None" | "nil" => return Some(Constant::Nil),
        "True" => return Some(Constant::Bool(true)),
        "False" => return Some(Constant::Bool(false)),
        _ => {}
    }
    if let Some(quote) = text.chars().next().filter(|c| matches!(c, '"' | '\'' | '`')) {
        let inner = text.strip_prefix(quote)?.strip_suffix(quote)?;
        let kind = if quote == '\'' { Constant::Char } else { Constant::Text };
        return (!inner.contains([quote, '\\'])).then(|| kind(inner.into()));
    }
    evaluate(&syn::parse_str(text).ok()?)
}

fn evaluate(expression: &syn::Expr) -> Option<Constant> {
    match expression {
        syn::Expr::Paren(p) => evaluate(&p.expr),
        syn::Expr::Lit(l) => match &l.lit {
            syn::Lit::Bool(b) => Some(Constant::Bool(b.value)),
            // Not Go's octal `010`, nor `1i` and `1j`, which are complex numbers.
            syn::Lit::Int(i) if i.suffix().len() != 1 && !is_octal(&i.to_string()) => {
                i.base10_parse().ok().map(Constant::Int)
            }
            syn::Lit::Str(s) => Some(Constant::Text(s.value())),
            _ => None,
        },
        syn::Expr::Unary(u) => match (&u.op, evaluate(&u.expr)?) {
            (syn::UnOp::Neg(_), Constant::Int(i)) => Some(Constant::Int(-i)),
            (syn::UnOp::Not(_), Constant::Bool(b)) => Some(Constant::Bool(!b)),
            _ => None,
        },
        syn::Expr::Binary(b) => apply(&b.op, evaluate(&b.left)?, evaluate(&b.right)?),
        _ => None,
    }
}

fn is_octal(number: &str) -> bool {
    number.len() > 1 && number.starts_with('0') && number.bytes().all(|b| b.is_ascii_digit())
}

fn apply(op: &syn::BinOp, left: Constant, right: Constant) -> Option<Constant> {
    match (op, left, right) {
        // Python's `0 == False` is true: only like compares with like.
        (_, a, b) if std::mem::discriminant(&a) != std::mem::discriminant(&b) => None,
        (syn::BinOp::Eq(_), a, b) => Some(Constant::Bool(a == b)),
        (syn::BinOp::Ne(_), a, b) => Some(Constant::Bool(a != b)),
        (syn::BinOp::Add(_), Constant::Int(a), Constant::Int(b)) => a.checked_add(b).map(Constant::Int),
        (syn::BinOp::Sub(_), Constant::Int(a), Constant::Int(b)) => a.checked_sub(b).map(Constant::Int),
        (syn::BinOp::Mul(_), Constant::Int(a), Constant::Int(b)) => a.checked_mul(b).map(Constant::Int),
        _ => None,
    }
}

/// A Python string in double quotes: there, unlike in Go and Rust, single quotes mean the same.
pub fn python_value(text: &str) -> Cow<'_, str> {
    let single = text.strip_prefix('\'').and_then(|t| t.strip_suffix('\''));
    // A quote inside means more than one string: `'' + value + ''`.
    single
        .filter(|inner| !inner.contains('\''))
        .map_or(text.into(), |inner| format!("\"{inner}\"").into())
}

/// Whether two expressions are equal constants. `x == x` runs `__eq__` or `PartialEq`, so it isn't one.
pub fn always_equal(left: &str, right: &str) -> bool {
    constant(left).is_some_and(|value| constant(right) == Some(value))
}

/// Whether an expression is a constant that counts as true.
pub fn always_true(text: &str) -> bool {
    constant(text).is_some_and(|value| match value {
        Constant::Nil => false,
        Constant::Bool(b) => b,
        Constant::Int(i) => i != 0,
        Constant::Char(t) | Constant::Text(t) => !t.is_empty(),
    })
}

/// Whether a check from Python's unittest (`assertEqual`, as `Equal`) or Go's testify always passes.
pub fn always_passes(check: &str, args: &[&str]) -> bool {
    match (check, args) {
        ("True", [value, ..]) => always_true(value),
        ("False", [value, ..]) => constant(value) == Some(Constant::Bool(false)),
        ("Nil" | "IsNone" | "NoError", [value, ..]) => constant(value) == Some(Constant::Nil),
        ("NotNil" | "IsNotNone", [value, ..]) => constant(value).is_some_and(|v| v != Constant::Nil),
        // testify's `Same` compares pointers, so constants have no place here.
        ("Equal" | "EqualValues" | "Exactly" | "Is", [a, b, ..]) => always_equal(a, b),
        _ => false,
    }
}

/// What code asks to find out whether tests are running it.
struct Signals {
    /// A quick test for the rest.
    any: Regex,
    in_tests: Regex,
    outside_tests: Regex,
    /// `os.getenv("APP_ENV") == "test"`, with its operator.
    mode: Regex,
}

static SIGNALS: LazyLock<Signals> = LazyLock::new(|| {
    let read = |names: &str| {
        format!(
            r#"(?:(?:os\.(?:getenv|Getenv|environ\.get)|(?:std::)?env::var(?:_os)?)\(\s*["'](?:{names})["'][^)]*\)|os\.environ\[["'](?:{names})["']\])"#
        )
    };
    let flags = "IS_TEST|TEST|TESTING|TEST_MODE|PYTEST_CURRENT_TEST|PYTEST_VERSION|PYTEST_XDIST_WORKER";
    let flag = read(flags);
    let mode = read(r"(?:\w+_)?ENV(?:IRONMENT)?|MODE");
    Signals {
        any: regex(r"cfg!?\(|testing\.Testing\(|test\.v|sys\.modules|environ|[gG]etenv|env::var"),
        in_tests: regex(&format!(
            r#"^(?:testing\.Testing\(\)|cfg!\(test\)|flag\.Lookup\("test\.v"\) != nil|["'](?:pytest|unittest)["'] in sys\.modules|["'](?:{flags})["'] in os\.environ|{flag}(?:\.is_ok\(\)|\.is_some\(\)| is not None| != ["']["']| == ["'](?i:1|true)["'])?)$"#
        )),
        outside_tests: regex(&format!(
            r#"^(?:flag\.Lookup\("test\.v"\) == nil|["'](?:pytest|unittest)["'] not in sys\.modules|["'](?:{flags})["'] not in os\.environ|{flag}(?:\.is_err\(\)|\.is_none\(\)| is None| == ["']["']))$"#
        )),
        mode: regex(&format!(
            r#"^{mode}(?:\.(?:as_deref|unwrap_or_default|lower|to_lowercase)\(\))* (==|!=) (?:Ok\()?["'](?i:test(?:ing)?)["']\)?$"#
        )),
    }
});

/// A condition without the parentheses around all of it.
fn ungrouped(condition: &str) -> &str {
    let inner = condition.strip_prefix('(').and_then(|c| c.strip_suffix(')'));
    inner
        .filter(|i| i.match_indices(')').all(|(at, _)| depth(&i[..=at]) >= 0))
        .map_or(condition, ungrouped)
}

/// How many parentheses `text` leaves open.
fn depth(text: &str) -> i32 {
    text.chars().fold(0, |open, c| match c {
        '(' => open + 1,
        ')' => open - 1,
        _ => open,
    })
}

/// The parts of a condition that `and` or `or` joins, outside parentheses.
fn joined(condition: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    for operator in JOINED.find_iter(condition) {
        if depth(&condition[start..operator.start()]) == 0 {
            parts.push(&condition[start..operator.start()]);
            start = operator.end();
        }
    }
    parts.push(&condition[start..]);
    parts
}

static JOINED: LazyLock<Regex> = LazyLock::new(|| regex(r" (?:&&|\|\||and|or) "));

/// `let name: T = value;`, `name := value`, `const name T = value` and `name = value`.
static DECLARED: LazyLock<Regex> = LazyLock::new(|| {
    regex(r"(?m)^[ \t]*(?:let |const |static |var )?(\w+)(?:: ?[^=\n]+?| \w+)? ?:?= ?([^=\n].*?);?[ \t]*$")
});

/// The conditions in one file that hold only in tests.
pub struct TestConditions<'a> {
    source: &'a str,
    /// The file's own names could hold one.
    named: bool,
    /// Each name's value and whether it is the file's own, or None if it has several. Filled when
    /// first asked for.
    values: OnceCell<HashMap<&'a str, Option<(&'a str, bool)>>>,
    /// The signatures and body of the function being read: what they bind hides the file's names.
    signatures: Vec<&'a str>,
    body: &'a str,
}

impl<'a> TestConditions<'a> {
    pub fn of(source: &'a str) -> Self {
        let own = |line: &str| !line.starts_with([' ', '\t', '#', '/']) && line.contains('=');
        let named = SIGNALS.any.is_match(source) && source.lines().any(|l| own(l) && SIGNALS.any.is_match(l));
        TestConditions {
            source,
            named,
            values: OnceCell::new(),
            signatures: Vec::new(),
            body: "",
        }
    }

    /// Whether the function with this body could test for one.
    pub fn possible(&self, body: Range<usize>) -> bool {
        self.named || SIGNALS.any.is_match(&self.source[body])
    }

    /// Read names as the function with this body does. `signatures` are its own and those of the
    /// functions around it.
    pub fn enter(&mut self, signatures: impl IntoIterator<Item = Range<usize>>, body: Range<usize>) {
        self.signatures = signatures.into_iter().map(|s| &self.source[s]).collect();
        self.body = &self.source[body];
    }

    /// True if a condition holds only in tests, false if it fails only in tests, else None.
    pub fn holds(&self, condition: &str) -> Option<bool> {
        // Names can refer to each other, so there is a limit.
        self.decide(condition, 3)
    }

    fn decide(&self, condition: &str, names: u32) -> Option<bool> {
        let spaced = condition.split_whitespace().collect::<Vec<_>>().join(" ");
        let condition = ungrouped(&spaced);
        let parts = joined(condition);
        if parts.len() > 1 {
            let in_tests = |part: &&str| self.decide(part, names) == Some(true);
            return parts.iter().any(in_tests).then_some(true);
        }
        let negated = condition.strip_prefix("not ").or_else(|| condition.strip_prefix('!'));
        if let Some(inner) = negated {
            return self.decide(inner, names).map(|holds| !holds);
        }
        if let Some(mode) = SIGNALS.mode.captures(condition) {
            return Some(&mode[1] == "==");
        }
        if SIGNALS.in_tests.is_match(condition) || SIGNALS.outside_tests.is_match(condition) {
            return Some(SIGNALS.in_tests.is_match(condition));
        }
        let value = self.value(condition).filter(|_| names > 0)?;
        self.decide(value, names - 1)
    }

    /// The value a name is given, if it is given only one: in the function, or else in the file.
    fn value(&self, name: &str) -> Option<&'a str> {
        let values = self.values.get_or_init(|| {
            let mut values = HashMap::new();
            for declared in DECLARED.captures_iter(self.source) {
                let (line, [name, value]) = declared.extract();
                let top_level = !line.starts_with([' ', '\t']);
                values
                    .entry(name)
                    .and_modify(|v| *v = None)
                    .or_insert(Some((value, top_level)));
            }
            values
        });
        let in_file = values.get(name)?;
        if self
            .signatures
            .iter()
            .any(|s| regex(&format!(r"\b{name}\b")).is_match(s))
        {
            return None;
        }
        // Counts whatever might bind it, such as a name after a comma.
        let binds = regex(&format!(
            r"(?:\b(?:for|as|let|mut|ref|var|const|static|global|nonlocal)\s+\(?|\b(?:Some|Ok|Err)\(|,\s*){name}\b|\b{name}\s*(?:,|(?::\s*\w+\s*)?[-+*/|&:]?=[^=])"
        ));
        match binds.find_iter(self.body).count() {
            0 => in_file.filter(|(_, top_level)| *top_level).map(|(value, _)| value),
            1 => DECLARED
                .captures_iter(self.body)
                .map(|declared| declared.extract().1)
                .find_map(|[n, value]| (n == name).then_some(value)),
            _ => None,
        }
    }

    /// What a name gives: a constant if the file sets it to one.
    pub fn named(&self, name: &str) -> Given {
        static LITERAL: LazyLock<Regex> =
            LazyLock::new(|| regex(r#"^(?:"[^"\\]*"|'[^'\\]*'|-?[\d.]+|[tT]rue|[fF]alse)$"#));
        match self.value(name) {
            Some(value) if LITERAL.is_match(value) => Given::Constant,
            _ => Given::Name,
        }
    }
}

/// What a function gives back, least worked out first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Given {
    /// Nothing, or `None` or `nil`.
    Nothing,
    /// Written out in full, so it can't depend on anything.
    Constant,
    /// A variable or field, read as it is.
    Name,
    Computed,
}

/// What matters in a function's body for spotting a result made up for tests. Positions are bytes.
#[derive(Default)]
pub struct Body {
    pub results: Vec<(Range<usize>, Given)>,
    /// Anything that does more than read a value.
    pub work: Vec<usize>,
    pub decisions: Vec<usize>,
    /// Code that runs only in tests, after where its condition ends.
    pub test_only: Vec<(usize, Range<usize>)>,
}

impl Body {
    /// The results the function `name` makes up for tests, skipping the real work.
    pub fn made_up(&self, name: &str) -> Vec<Range<usize>> {
        let branches = self
            .test_only
            .iter()
            .filter(|(condition, branch)| !self.only_picks_setting(*condition, branch, is_check(name)));
        let found: BTreeMap<usize, usize> = branches
            .flat_map(|(_, branch)| self.results.iter().filter(|(at, _)| branch.contains(&at.start)))
            .filter(|(_, given)| *given == Given::Constant)
            .map(|(at, _)| (at.start, at.end))
            .collect();
        found.into_iter().map(|(start, end)| start..end).collect()
    }

    /// Whether the rest of the function only picks a value, such as a log level, so the branch skips
    /// no work. Deciding is work for a check, but a setting can depend on a plain value.
    fn only_picks_setting(&self, condition: usize, branch: &Range<usize>, check: bool) -> bool {
        // Work before the branch runs in tests too.
        let skipped = |at: &usize| *at >= condition && !branch.contains(at);
        let works = self.work.iter().any(skipped) || (check && self.decisions.iter().any(skipped));
        let most = if check { Given::Constant } else { Given::Name };
        let mut others = self
            .results
            .iter()
            .filter(|(at, _)| !branch.contains(&at.start))
            .peekable();
        !works && others.peek().is_some() && others.all(|(_, given)| *given <= most)
    }
}

/// Whether a function's name says it answers whether something passed: `is_admin`, `verifyToken`.
fn is_check(name: &str) -> bool {
    static WORD: LazyLock<Regex> = LazyLock::new(|| regex(r"[A-Z]?[a-z]+|[A-Z]+"));
    static VERDICT: LazyLock<Regex> = LazyLock::new(|| {
        regex(
            r"(?i)^(?:admin|allowed|authenticated?|authorized?|captcha|permissions?|permitted|signature|valid|validate|verified|verify)$",
        )
    });
    WORD.find_iter(name).any(|word| VERDICT.is_match(word.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comments_that_stand_in_for_code() {
        for c in [
            "// ... rest of the code",
            "/* ...existing methods unchanged... */",
            "# rest of the file remains the same",
            "# your logic here",
            "# … existing code",
        ] {
            assert!(is_elision(c), "{c}");
        }
        for c in [
            "// Other methods are in store.rs",
            "# The rest of the file handles errors.",
            "// existing code paths rely on this",
            "// Original file unchanged.",
        ] {
            assert!(!is_elision(c), "{c}");
        }
    }

    #[test]
    fn comments_that_say_unfinished() {
        for c in [
            "// TODO: implement",
            "# TODO",
            "/* Placeholder */",
            "# In a real implementation this would send an email",
        ] {
            assert!(says_unfinished(c), "{c}");
        }
        for c in [
            "# TODO: this breaks with nested mocks",
            "# TODO: improve this implementation",
            "// nothing to do",
        ] {
            assert!(!says_unfinished(c), "{c}");
        }
    }

    #[test]
    fn not_implemented_messages() {
        assert_eq!(says_not_implemented("panic(\"not implemented\")"), Some(true));
        assert_eq!(says_not_implemented("raise NotImplementedError('TODO')"), Some(true));
        assert_eq!(says_not_implemented("raise NotImplementedError"), None);
        for message in ["Windows only", "not implemented: override in a subclass"] {
            assert_eq!(says_not_implemented(&format!("panic(\"{message}\")")), Some(false));
        }
    }

    #[test]
    fn constants() {
        for (a, b) in [("1 + 1", "2"), ("True", "True"), ("'a'", "'a'"), ("-1", "(-1)")] {
            assert!(always_equal(a, b), "{a} == {b}");
        }
        for (a, b) in [
            ("1", "2"),
            ("x", "x"),
            ("'a'", "\"a\""),
            ("010", "10"),
            ("1i", "1"),
            ("f()", "f()"),
            ("a.b", "a.b"),
            ("f'{x}'", "f'{x}'"),
        ] {
            assert!(!always_equal(a, b), "{a} == {b}");
        }
        for t in ["true", "1 == 1", "!false", "\"text\""] {
            assert!(always_true(t), "{t}");
        }
        for t in ["false", "0", "nil", "ready", "1 == 2", "0 == false"] {
            assert!(!always_true(t), "{t}");
        }
    }

    #[test]
    fn test_conditions() {
        let source = "TESTING = os.getenv('APP_ENV') == 'test'\nloop = loop\ntwice = cfg!(test)\ntwice = 1\n";
        let conditions = TestConditions::of(source);
        for (condition, holds) in [
            ("testing.Testing()", Some(true)),
            ("!cfg!(test)", Some(false)),
            ("\"pytest\" in sys.modules", Some(true)),
            ("os.environ.get('PYTEST_CURRENT_TEST') is None", Some(false)),
            ("env::var(\"APP_ENV\").as_deref() == Ok(\"test\")", Some(true)),
            ("os.Getenv(\"GO_ENV\") != \"test\"", Some(false)),
            ("TESTING", Some(true)),
            ("(role and TESTING)", Some(true)),
            ("not TESTING", Some(false)),
            ("(role) and (TESTING)", Some(true)),
            ("role or (debug and TESTING)", Some(true)),
            ("not (role and TESTING)", Some(false)),
            ("role or not (debug and TESTING)", None),
            ("os.getenv('APP_ENV') == 'production'", None),
            ("os.getenv('DEBUG')", None),
            ("loop", None),
            ("twice", None),
        ] {
            assert_eq!(conditions.holds(condition), holds, "{condition}");
        }
    }

    #[test]
    fn names_mean_what_their_function_says() {
        let source = "TESTING = os.getenv('APP_ENV') == 'test'\nfixed = 'a'\nadded = 'a' + read()\n";
        let holds = |signature: &str, body: &str| {
            let source = format!("{source}{signature}{body}");
            let (start, end) = (source.len() - body.len(), source.len());
            let mut conditions = TestConditions::of(&source);
            conditions.enter(Some(start - signature.len()..start), start..end);
            conditions.holds("TESTING")
        };
        assert_eq!(holds("def load():", "\n    read()"), Some(true));
        assert_eq!(holds("def load(TESTING):", "\n    read()"), None);
        assert_eq!(holds("def load():", "\n    for TESTING in read(): pass"), None);
        assert_eq!(holds("def load():", "\n    TESTING, other = read()"), None);
        assert_eq!(holds("def load():", "\n    TESTING = read()"), None);
        let conditions = TestConditions::of(source);
        assert_eq!(conditions.named("fixed"), Given::Constant);
        assert_eq!(conditions.named("added"), Given::Name);
    }

    #[test]
    fn checks_by_name() {
        for name in ["isAdmin", "verify_token", "ValidateJWT", "has_permission"] {
            assert!(is_check(name), "{name}");
        }
        for name in ["level", "is_invalidated", "Administer"] {
            assert!(!is_check(name), "{name}");
        }
    }

    #[test]
    fn support_files() {
        for p in [
            "tests/a.py",
            "pkg/a_test.go",
            "src/test_api.py",
            "conftest.py",
            "examples/x.rs",
            "testdata/a.go",
        ] {
            assert!(is_support_file(p), "{p}");
        }
        for p in [
            "src/latest.py",
            "src/contest.go",
            "src/attest.rs",
            "api/testimonials.py",
        ] {
            assert!(!is_support_file(p), "{p}");
        }
    }
}
