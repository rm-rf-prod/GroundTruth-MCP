use crate::jsfmt::to_fixed;
use crate::kernel_data::section;

#[test]
fn to_fixed_matches_node_on_the_corpus() {
    let rows = section("toFixed")
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    assert!(rows.len() > 1000);
    for row in rows {
        let (x, digits, text) = (
            row[0].as_f64().unwrap_or(f64::NAN),
            row[1].as_u64().unwrap_or(0),
            row[2].as_str().unwrap_or(""),
        );
        assert_eq!(to_fixed(x, digits as u32), text, "{x}.toFixed({digits})");
    }
}
