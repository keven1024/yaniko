use std::time::Duration;

pub fn format_duration(duration: Duration) -> String {
    let seconds = duration.as_secs_f64();

    match seconds {
        0.0 => "0ms".to_string(),
        value if value >= 86_400.0 => format_value(value / 86_400.0, "d"),
        value if value >= 3_600.0 => format_value(value / 3_600.0, "h"),
        value if value >= 60.0 => format_value(value / 60.0, "m"),
        value if value >= 1.0 => format_value(value, "s"),
        value if value >= 0.001 => format_value(value * 1_000.0, "ms"),
        value if value >= 0.000_001 => format_value(value * 1_000_000.0, "µs"),
        value => format_value(value * 1_000_000_000.0, "ns"),
    }
}

fn format_value(value: f64, unit: &str) -> String {
    let value = format!("{value:.3}");
    let value = value.trim_end_matches('0').trim_end_matches('.');
    format!("{value}{unit}")
}
