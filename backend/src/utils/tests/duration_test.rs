use std::time::Duration;

use crate::utils::format_duration;

// 耗时应按量级选择单位，零时长显示为 0ms。
#[test]
fn formats_duration_with_one_unit_and_three_decimal_places() {
    assert_eq!(format_duration(Duration::from_millis(1_234)), "1.234s");
    assert_eq!(format_duration(Duration::from_micros(501)), "501µs");
    assert_eq!(format_duration(Duration::ZERO), "0ms");
}
