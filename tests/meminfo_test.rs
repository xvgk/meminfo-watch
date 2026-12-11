#[path = "../src/meminfo.rs"]
mod meminfo;

use std::io::Cursor;

use meminfo::{format_report, parse_meminfo, Pressure};

const SAMPLE: &str = r#"MemTotal:       16384000 kB
MemFree:         1200000 kB
MemAvailable:    2202000 kB
Buffers:          300000 kB
Cached:          4000000 kB
"#;

#[test]
fn parses_core_fields() {
    let info = parse_meminfo(Cursor::new(SAMPLE)).expect("sample parses");
    assert_eq!(info.mem_total_kb, 16_384_000);
    assert_eq!(info.mem_available_kb, 2_202_000);
    assert_eq!(info.mem_free_kb, 1_200_000);
    assert_eq!(info.buffers_kb, 300_000);
    assert_eq!(info.cached_kb, 4_000_000);
}

#[test]
fn computes_used_percent_from_available() {
    let info = parse_meminfo(Cursor::new(SAMPLE)).expect("sample parses");
    let used = info.used_percent();
    assert!((used - 86.56).abs() < 0.01, "used={used}");
}

#[test]
fn classifies_pressure_thresholds() {
    let info = parse_meminfo(Cursor::new(SAMPLE)).expect("sample parses");
    assert_eq!(info.pressure(90.0, 95.0), Pressure::Ok);
    assert_eq!(info.pressure(80.0, 95.0), Pressure::Warn);
    assert_eq!(info.pressure(70.0, 85.0), Pressure::Critical);
}

#[test]
fn falls_back_when_available_is_missing() {
    let input = r#"MemTotal: 1000 kB
MemFree: 100 kB
Buffers: 50 kB
Cached: 150 kB
"#;
    let info = parse_meminfo(Cursor::new(input)).expect("fallback parses");
    assert_eq!(info.mem_available_kb, 300);
    assert!((info.used_percent() - 70.0).abs() < 0.001);
}

#[test]
fn rejects_missing_total() {
    let input = "MemFree: 100 kB\n";
    let error = parse_meminfo(Cursor::new(input)).expect_err("missing total fails");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
}

#[test]
fn exact_critical_threshold_is_critical() {
    let input = "MemTotal: 1000 kB\nMemAvailable: 100 kB\n";
    let info = parse_meminfo(Cursor::new(input)).expect("sample parses");
    assert_eq!(info.pressure(80.0, 90.0), Pressure::Critical);
}

#[test]
fn formats_report_line() {
    let info = parse_meminfo(Cursor::new(SAMPLE)).expect("sample parses");
    let report = format_report(&info, 90.0, 95.0);
    assert_eq!(
        report,
        "mem_total_kb=16384000 mem_available_kb=2202000 used_pct=86.6 pressure=ok"
    );
}
