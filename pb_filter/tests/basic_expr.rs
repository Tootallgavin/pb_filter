use pb_filter::{Expr, Field};

#[test]
fn expr_and_or_not_formatting() {
    let a = Expr::atom("a = 1");
    let b = Expr::atom("b = 2");

    assert_eq!(a.clone().and(b.clone()).to_string(), "(a = 1) && (b = 2)");
    assert_eq!(a.clone().or(b.clone()).to_string(), "(a = 1) || (b = 2)");

    assert_eq!(a.not().to_string(), "!(a = 1)");
}

#[test]
fn field_eq_and_contains_and_numeric_ops() {
    const STATUS: Field<String> = Field::new("status");
    const ORD: Field<i64> = Field::new("instance_ordinal");

    assert_eq!(STATUS.eq("running").to_string(), "status = 'running'");
    assert_eq!(STATUS.contains("cam").to_string(), "status ~ 'cam'");

    assert_eq!(ORD.gte(2).to_string(), "instance_ordinal >= 2");
    assert_eq!(ORD.lt(10).to_string(), "instance_ordinal < 10");
}

#[test]
fn null_any_in_ops() {
    const TAGS: Field<String> = Field::new("tags");
    const OWNER: Field<String> = Field::new("owner");

    assert_eq!(OWNER.is_null().to_string(), "owner = null");
    assert_eq!(OWNER.is_not_null().to_string(), "owner != null");

    assert_eq!(TAGS.any_eq("abc").to_string(), "tags ?= 'abc'");

    let f = OWNER.in_(["a", "b", "c"]);
    assert_eq!(
        f.to_string(),
        "(owner = 'a') || (owner = 'b') || (owner = 'c')"
    );
}

#[test]
fn escaping_single_quotes() {
    const NAME: Field<String> = Field::new("name");
    assert_eq!(
        NAME.eq("O'Hara").to_string(),
        "name = 'O\\'Hara'".to_string()
    );
}
