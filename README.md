# pb_filter_workspace

Typed, ergonomic filter building for **PocketBase** in Rust.

This workspace contains:

- **`pb_filter`**: a small filter expression DSL (AST) that renders to PocketBase filter strings
- **`pb_filter_derive`**: a `#[derive(PbFilter)]` proc-macro that generates typed “field handles” from your model structs

The goal is to make PocketBase filtering feel like this:

```rust
#[derive(PbFilter)]
struct Model {
    pub id: String,

    #[serde(rename = "health")]
    pub status: String,

    #[pb(name = "orgId")]
    pub org_id: String,

    #[pb(path = "user.email")]
    pub user_email: String,

    pub ordinal: i64,
}

let filter = ModelFilter
    .status.eq("running".to_string())
    .and(ModelFilter.org_id.eq("org-1".to_string()))
    .and(ModelFilter.user_email.contains("@example.com"))
    .and(ModelFilter.ordinal.gte(2)).to_string();

client.records("modes").list().filter(&filter);
```

## Operations

### Expression composition (`Expr`)
Build bigger filters by composing expressions:

- `expr.and(other)` → `(... && ...)`
- `expr.or(other)` → `(... || ...)`
- `expr.not()` → `(!(...))`

> Note: chained `and/or` calls are flattened into a single `(... && ... && ...)` / `(... || ... || ...)` expression for stable output.

---

### Field operations (`Field<T>`)

#### Common (all `Field<T>`)
- `field.eq(value)` → `field = <lit>`
- `field.ne(value)` → `field != <lit>`
- `field.is_null()` → `field = null`
- `field.is_not_null()` → `field != null`
- `field.in_(iter)` → OR-of-equals  
  `field.in_(["a","b"])` → `(field = 'a' || field = 'b')`
- `field.any_eq(value)` → `field ?= <lit>`  
  Useful for multi-select / relation array fields.

#### Comparisons (numeric-ish)
Available on `Field<T>` for any `value` that implements `PbLit` (e.g. `i64`, `f64`):

- `field.gt(value)` → `field > <lit>`
- `field.gte(value)` → `field >= <lit>`
- `field.lt(value)` → `field < <lit>`
- `field.lte(value)` → `field <= <lit>`

#### String operations (`Field<String>`)
- `field.contains("x")` → `field ~ 'x'`
- `field.not_contains("x")` → `field !~ 'x'`
- `field.starts_with("pre")` → `field ~ 'pre%'`
- `field.ends_with("suf")` → `field ~ '%suf'`

---

### Literal support (`PbLit`)
These Rust types are currently supported as PocketBase literals:

- Strings: `&str`, `String` → `'...'` (with escaping for `\` and `'`)
- Numbers: `i8/i16/i32/i64/isize`, `u8/u16/u32/u64/usize`, `f32/f64`
- `bool` → `true` / `false`
