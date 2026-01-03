use pb_filter_derive::PbFilter;

#[derive(PbFilter)]
struct OkModel {
    status: String,
    count: i64,
}

fn main() {
    let _ = OkModelFilter.status.eq("running").and(OkModelFilter.count.gte(1));
}
