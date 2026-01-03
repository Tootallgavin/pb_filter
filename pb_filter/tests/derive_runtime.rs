use pb_filter::Field;
use pb_filter_derive::PbFilter;

#[allow(dead_code)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PbFilter)]
struct Model {
    pub id: String,

    #[serde(rename = "status")]
    pub status: String,

    #[pb(name = "orgId")]
    pub org_id: String,

    #[pb(path = "user.email")]
    pub user_email: String,

    pub instance_ordinal: i64,
}

#[test]
fn derive_creates_const_and_fields_render_correctly() {
    let filter = ModelFilter
        .status
        .eq("running")
        .and(ModelFilter.org_id.eq("org-1"))
        .and(ModelFilter.user_email.contains("@example.com"))
        .and(ModelFilter.instance_ordinal.gte(2))
        .to_string();

    assert_eq!(
        filter,
        "(status = 'running') && (orgId = 'org-1') && (user.email ~ '@example.com') && (instance_ordinal >= 2)"
    );
}

#[test]
fn and_flattens_chains() {
    const A: Field<i64> = Field::new("a");
    const B: Field<i64> = Field::new("b");
    const C: Field<i64> = Field::new("c");

    let f = A.gte(1).and(B.lt(10)).and(C.eq(7));

    assert_eq!(f.to_string(), "(a >= 1) && (b < 10) && (c = 7)");
}

#[test]
fn or_flattens_chains() {
    const S: Field<String> = Field::new("status");

    let f = S.eq("running").or(S.eq("stopped")).or(S.eq("failed"));
    assert_eq!(
        f.to_string(),
        "(status = 'running') || (status = 'stopped') || (status = 'failed')"
    );
}

#[test]
fn mixed_and_or_keeps_grouping() {
    const S: Field<String> = Field::new("status");
    const ORG: Field<String> = Field::new("org");

    // (status='running' || status='stopped') && org='abc'
    let f = S.eq("running").or(S.eq("stopped")).and(ORG.eq("abc"));

    assert_eq!(
        f.to_string(),
        "((status = 'running') || (status = 'stopped')) && (org = 'abc')"
    );
}

#[test]
fn not_wraps_expression() {
    const S: Field<String> = Field::new("status");

    let f = S.eq("running").not();

    assert_eq!(f.to_string(), "!(status = 'running')");
}

#[test]
fn string_escaping_backslash_and_quote() {
    const NAME: Field<String> = Field::new("name");

    // backslash + single quote
    let f = NAME.eq(r"c:\temp\O'Hara");
    assert_eq!(f.to_string(), "name = 'c:\\\\temp\\\\O\\'Hara'");
}

#[test]
fn contains_and_not_contains_render() {
    const NOTE: Field<String> = Field::new("note");

    assert_eq!(NOTE.contains("abc").to_string(), "note ~ 'abc'");
    assert_eq!(NOTE.not_contains("xyz").to_string(), "note !~ 'xyz'");
}

#[test]
fn starts_with_and_ends_with_render() {
    const TITLE: Field<String> = Field::new("title");

    assert_eq!(TITLE.starts_with("pre").to_string(), "title ~ 'pre%'");
    assert_eq!(TITLE.ends_with("suf").to_string(), "title ~ '%suf'");
}

#[test]
fn null_checks_render() {
    const OWNER: Field<String> = Field::new("owner");

    assert_eq!(OWNER.is_null().to_string(), "owner = null");
    assert_eq!(OWNER.is_not_null().to_string(), "owner != null");
}

#[test]
fn any_eq_renders_question_equals() {
    const TAGS: Field<String> = Field::new("tags");
    assert_eq!(TAGS.any_eq("abc").to_string(), "tags ?= 'abc'");
}

#[test]
fn in_renders_or_chain_and_flattens() {
    const STATUS: Field<String> = Field::new("status");

    let f = STATUS.in_(["running", "stopped", "failed"]);
    assert_eq!(
        f.to_string(),
        "(status = 'running') || (status = 'stopped') || (status = 'failed')"
    );
}

#[test]
fn numeric_ops_render_correctly() {
    const N: Field<i64> = Field::new("n");
    const F: Field<f64> = Field::new("ratio");

    assert_eq!(N.gt(1).to_string(), "n > 1");
    assert_eq!(N.gte(2).to_string(), "n >= 2");
    assert_eq!(N.lt(3).to_string(), "n < 3");
    assert_eq!(N.lte(4).to_string(), "n <= 4");

    // float formatting uses Rust default Display
    assert_eq!(F.gte(0.5).to_string(), "ratio >= 0.5");
}

#[test]
fn chaining_in_and_and_combines_as_expected() {
    const STATUS: Field<String> = Field::new("status");
    const ORG: Field<String> = Field::new("org");

    let f = STATUS.in_(["running", "stopped"]).and(ORG.eq("abc"));

    assert_eq!(
        f.to_string(),
        "((status = 'running') || (status = 'stopped')) && (org = 'abc')"
    );
}

#[test]
fn empty_in_is_safe_placeholder() {
    // The current in_ implementation returns Expr::atom("()") on empty input.
    // This test documents that behavior.
    const X: Field<String> = Field::new("x");

    let f = X.in_::<String>(std::iter::empty());
    assert_eq!(f.to_string(), "()");
}
