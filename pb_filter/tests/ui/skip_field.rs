use pb_filter_derive::PbFilter;

#[derive(PbFilter)]
struct Skippy {
    #[pb(skip)]
    secret: String,
    status: String,
}

fn main() {
    // should fail: secret was skipped so it shouldn't exist on SkippyFilter
    let _ = SkippyFilter.secret.eq("x");
}
