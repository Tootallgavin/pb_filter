use std::fmt::Display;
use std::{fmt, marker::PhantomData};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expr {
    Atom(String),
    And(Vec<Expr>),
    Or(Vec<Expr>),
    Not(Box<Expr>),
}

impl Expr {
    pub fn atom(s: impl Into<String>) -> Expr {
        Expr::Atom(s.into())
    }

    pub fn and(self, rhs: Expr) -> Expr {
        match (self, rhs) {
            (Expr::And(mut a), Expr::And(b)) => {
                a.extend(b);
                Expr::And(a)
            }
            (Expr::And(mut a), b) => {
                a.push(b);
                Expr::And(a)
            }
            (a, Expr::And(mut b)) => {
                b.insert(0, a);
                Expr::And(b)
            }
            (a, b) => Expr::And(vec![a, b]),
        }
    }

    pub fn or(self, rhs: Expr) -> Expr {
        match (self, rhs) {
            (Expr::Or(mut a), Expr::Or(b)) => {
                a.extend(b);
                Expr::Or(a)
            }
            (Expr::Or(mut a), b) => {
                a.push(b);
                Expr::Or(a)
            }
            (a, Expr::Or(mut b)) => {
                b.insert(0, a);
                Expr::Or(b)
            }
            (a, b) => Expr::Or(vec![a, b]),
        }
    }

    pub fn not(self) -> Expr {
        Expr::Not(Box::new(self))
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn render(e: &Expr) -> String {
            match e {
                Expr::Atom(s) => s.clone(),
                Expr::Not(inner) => format!("!({})", render(inner)),
                Expr::And(parts) => parts
                    .iter()
                    .map(|p| format!("({})", render(p)))
                    .collect::<Vec<_>>()
                    .join(" && "),
                Expr::Or(parts) => parts
                    .iter()
                    .map(|p| format!("({})", render(p)))
                    .collect::<Vec<_>>()
                    .join(" || "),
            }
        }

        f.write_str(&render(self))
    }
}

/// Convert Rust values into PocketBase filter literals.
pub trait PbLit {
    fn to_pb_lit(&self) -> String;
}

fn escape_single_quotes(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\'', "\\'")
}

impl PbLit for str {
    fn to_pb_lit(&self) -> String {
        format!("'{}'", escape_single_quotes(self))
    }
}

impl<'a> PbLit for &'a str {
    fn to_pb_lit(&self) -> String {
        (*self).to_pb_lit()
    }
}

impl PbLit for String {
    fn to_pb_lit(&self) -> String {
        self.as_str().to_pb_lit()
    }
}

impl PbLit for &String {
    fn to_pb_lit(&self) -> String {
        self.as_str().to_pb_lit()
    }
}

impl PbLit for bool {
    fn to_pb_lit(&self) -> String {
        self.to_string()
    }
}
macro_rules! impl_num_lit {
    ($($t:ty),* $(,)?) => {$(
        impl PbLit for $t { fn to_pb_lit(&self) -> String { self.to_string() } }
    )*};
}
impl_num_lit!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64);

#[derive(Debug)]
pub struct Field<T> {
    pub(crate) name: &'static str,
    pub(crate) _t: PhantomData<fn() -> T>,
}
impl<T> Copy for Field<T> {}
impl<T> Clone for Field<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Field<T> {
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            _t: PhantomData,
        }
    }

    pub fn eq<V: PbLit>(self, v: V) -> Expr {
        Expr::atom(format!("{} = {}", self.name, v.to_pb_lit()))
    }
    pub fn ne<V: PbLit>(self, v: V) -> Expr {
        Expr::atom(format!("{} != {}", self.name, v.to_pb_lit()))
    }

    pub fn is_null(self) -> Expr {
        Expr::atom(format!("{} = null", self.name))
    }
    pub fn is_not_null(self) -> Expr {
        Expr::atom(format!("{} != null", self.name))
    }

    pub fn any_eq<V: PbLit>(self, v: V) -> Expr {
        Expr::atom(format!("{} ?= {}", self.name, v.to_pb_lit()))
    }

    pub fn gt<V: PbLit>(self, v: V) -> Expr {
        Expr::atom(format!("{} > {}", self.name, v.to_pb_lit()))
    }
    pub fn gte<V: PbLit>(self, v: V) -> Expr {
        Expr::atom(format!("{} >= {}", self.name, v.to_pb_lit()))
    }
    pub fn lt<V: PbLit>(self, v: V) -> Expr {
        Expr::atom(format!("{} < {}", self.name, v.to_pb_lit()))
    }
    pub fn lte<V: PbLit>(self, v: V) -> Expr {
        Expr::atom(format!("{} <= {}", self.name, v.to_pb_lit()))
    }

    pub fn in_<V: PbLit>(self, values: impl IntoIterator<Item = V>) -> Expr {
        // OR-of-eq, but also flattened by Expr::or
        let mut it = values.into_iter();
        let Some(first) = it.next() else {
            return Expr::atom("()".to_string());
        };
        let mut expr = self.eq(first);
        for v in it {
            expr = expr.or(self.eq(v));
        }
        expr
    }
}

impl Field<String> {
    pub fn contains(self, s: impl AsRef<str>) -> Expr {
        Expr::atom(format!("{} ~ {}", self.name, s.as_ref().to_pb_lit()))
    }
    pub fn not_contains(self, s: impl AsRef<str>) -> Expr {
        Expr::atom(format!("{} !~ {}", self.name, s.as_ref().to_pb_lit()))
    }
    pub fn starts_with(self, s: impl AsRef<str>) -> Expr {
        let escaped = escape_single_quotes(s.as_ref());
        Expr::atom(format!("{} ~ '{}%'", self.name, escaped))
    }
    pub fn ends_with(self, s: impl AsRef<str>) -> Expr {
        let escaped = escape_single_quotes(s.as_ref());
        Expr::atom(format!("{} ~ '%{}'", self.name, escaped))
    }
}
