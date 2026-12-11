use autoratchet::{go::analyse_go, lang::NativeAnalysis, python::analyse_python, rust::analyse_rust};

fn finds(analysis: &NativeAnalysis, rule: &str) -> bool {
    assert!(analysis.error.is_none(), "{:?}", analysis.error);
    analysis.findings.iter().any(|f| f.rule.ends_with(&format!("({rule})")))
}

/// A Go test file whose one test runs `body`.
fn go_tautology(import: &str, body: &str) -> bool {
    let source = format!(
        "package sample\nimport \"testing\"\nimport {import}\n\
         type recorder struct{{}}\nfunc (recorder) True(value bool) {{}}\n\
         func TestSample(t *testing.T) {{ {body} }}\n\
         func record() {{ a := recorder{{}}; a.True(true) }}\n"
    );
    finds(&analyse_go(&source), "no-tautological-assertion")
}

const ASSERT: &str = "\"github.com/stretchr/testify/assert\"";

#[test]
fn testify_same_compares_pointers() {
    assert!(!go_tautology(ASSERT, "assert.Same(t, 1, 1)"));
}

#[test]
fn a_go_rune_differs_from_a_string() {
    assert!(!go_tautology(ASSERT, "assert.Equal(t, 'a', \"a\")"));
}

#[test]
fn testify_under_an_import_alias() {
    assert!(go_tautology(&format!("a {ASSERT}"), "a.True(t, true)"));
}

#[test]
fn testify_objects_stay_in_their_function() {
    assert!(!go_tautology(ASSERT, "a := assert.New(t); a.True(false)"));
}

#[test]
fn python_quotes_mean_the_same() {
    assert!(finds(
        &analyse_python("assert 'a' == \"a\"\n"),
        "no-tautological-assertion"
    ));
}

#[test]
fn python_concatenation_is_worked_out() {
    let source =
        "class TestValue(unittest.TestCase):\n    def test_value(self):\n        self.assertTrue('' + value + '')\n";
    assert!(!finds(&analyse_python(source), "no-tautological-assertion"));
}

/// Whether a Python function returns a result made up for tests.
fn python_made_up(function: &str) -> bool {
    let source = format!("import os\nTESTING = os.getenv('APP_ENV') == 'test'\n{function}");
    finds(&analyse_python(&source), "no-test-env-branch")
}

#[test]
fn python_names_follow_scope() {
    assert!(python_made_up(
        "def load():\n    if TESTING:\n        return 'cached'\n    return read()\n"
    ));
    assert!(!python_made_up(
        "def load(TESTING):\n    if TESTING:\n        return 'cached'\n    return read()\n"
    ));
}

#[test]
fn python_names_for_computed_results() {
    assert!(!python_made_up(
        "def load():\n    result = 'prefix' + read()\n    if TESTING:\n        return result\n    return read()\n"
    ));
}

#[test]
fn a_guarded_rust_arm_handles_one_failure() {
    let source = "fn read() -> Result<Vec<u8>, std::io::Error> {\n    match std::fs::read(\"cache\") {\n        Ok(data) => Ok(data),\n        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),\n        Err(e) => Err(e),\n    }\n}\n";
    assert!(!finds(&analyse_rust(source), "no-silent-fallback"));
}
