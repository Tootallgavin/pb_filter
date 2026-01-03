use pb_filter_derive::PbFilter;

#[derive(PbFilter)]
struct Gen<T> {
    a: T,
}

fn main() {}
