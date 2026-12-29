//! Grouping and reporting, which work without a server.
use proptest::prelude::*;
use std::time::Duration;
use valkey_footprint::{Expiry, Footprint, Key, format_bytes};

fn key(name: &str, bytes: u64) -> Key {
    Key::new(name, bytes, Expiry::Never)
}

fn prefixes(footprint: &Footprint) -> Vec<(String, u64)> {
    footprint
        .report()
        .groups()
        .iter()
        .map(|g| (g.prefix().to_owned(), g.bytes()))
        .collect()
}

#[test]
fn the_last_segment_is_not_part_of_the_prefix() {
    let keys = [
        key("a", 1),
        key("b:1", 20),
        key("b:c:1", 300),
        key("b:c:d:1", 4000),
    ];
    let grouped = |depth| {
        let mut footprint = Footprint::new().depth(depth);
        footprint.extend(&keys);
        prefixes(&footprint)
    };
    let expect = |list: &[(&str, u64)]| -> Vec<(String, u64)> {
        list.iter().map(|(p, b)| ((*p).to_owned(), *b)).collect()
    };
    assert_eq!(grouped(1), expect(&[("b", 4320), ("", 1)]));
    assert_eq!(grouped(2), expect(&[("b:c", 4300), ("b", 20), ("", 1)]));
    assert_eq!(grouped(0), grouped(1));
}

#[test]
fn expiry_is_summarised() {
    let mut footprint = Footprint::new();
    let expires = |s| Expiry::In(Duration::from_secs(s));
    footprint.add(&Key::new("a:1", 10, Expiry::Never));
    footprint.add(&Key::new("a:2", 30, expires(5)));
    footprint.add(&Key::new("a:3", 20, expires(90)));
    footprint.add(&Key::new("b:1", 1, Expiry::Never));
    let report = footprint.report();
    let a = &report.groups()[0];
    assert_eq!(
        (a.keys(), a.never_expires(), a.never_expires_bytes()),
        (3, 1, 10)
    );
    assert_eq!(
        (a.largest(), a.longest_expiry()),
        (30, Some(Duration::from_secs(90)))
    );
    assert_eq!(report.groups()[1].longest_expiry(), None);
    assert_eq!(
        (report.keys(), report.bytes(), report.never_expires_bytes()),
        (4, 61, 11)
    );
}

#[test]
fn the_number_of_prefixes_is_bounded() {
    let mut footprint = Footprint::new().max_groups(2);
    for i in 0..10 {
        footprint.add(&key(&format!("{i}:x"), 1));
    }
    let report = footprint.report();
    assert_eq!(report.groups().len(), 3);
    assert!(report.groups()[0].is_overflow());
    assert_eq!(report.groups()[0].keys(), 8);
    assert!(report.to_string().contains("(other prefixes)"));
}

#[test]
fn unusual_names_are_readable_and_safe_to_print() {
    let mut footprint = Footprint::new();
    footprint.add(&Key::new(b"\xff\x00:1".to_vec(), 2, Expiry::Never));
    footprint.add(&Key::new(b"\x1b[31mred:1".to_vec(), 1, Expiry::Never));
    let report = footprint.report();
    assert_eq!(report.groups()[0].prefix(), "\\xff\0");
    assert!(!report.to_string().contains(['\x1b', '\0']));
}

#[test]
fn the_table_can_be_shortened() {
    let mut footprint = Footprint::new();
    footprint.extend(&[key("cart:1", 3 * 1024), key("page:1", 1024), key("x", 10)]);
    let table = format!("{:.1}", footprint.report());
    assert_eq!(
        table,
        "\
PREFIX        KEYS      MEMORY   SHARE     LARGEST  NEVER EXPIRES
cart             1     3.0 KiB   74.8%     3.0 KiB              1
… and 2 more prefixes

3 keys, 4.0 KiB, of which 4.0 KiB never expire
"
    );
    assert!(
        Footprint::new()
            .report()
            .to_string()
            .contains("0 keys, 0 B")
    );
}

#[test]
fn sizes_round_to_the_next_unit() {
    assert_eq!(format_bytes(1023), "1023 B");
    assert_eq!(format_bytes(1024 * 1024 - 1), "1.0 MiB");
    assert_eq!(format_bytes(u64::MAX), "16.0 EiB");
}

#[cfg(feature = "serde")]
#[test]
fn reports_can_be_serialized() {
    let mut footprint = Footprint::new();
    footprint.add(&Key::new("a:1", 5, Expiry::In(Duration::from_millis(2500))));
    let json = serde_json::to_value(footprint.report()).unwrap();
    assert_eq!(json["groups"][0]["prefix"], "a");
    assert_eq!(json["groups"][0]["longest_expiry_seconds"], 2);
}

proptest! {
    #[test]
    fn nothing_is_lost_or_counted_twice(
        keys in prop::collection::vec(("[ab:]{0,6}", 0_u64..1000), 0..60),
        depth in 0_usize..4,
        max_groups in 0_usize..5,
    ) {
        let mut footprint = Footprint::new().depth(depth).max_groups(max_groups);
        for (name, bytes) in &keys {
            footprint.add(&key(name, *bytes));
        }
        let report = footprint.report();
        prop_assert_eq!(report.keys(), keys.len() as u64);
        prop_assert_eq!(report.bytes(), keys.iter().map(|k| k.1).sum::<u64>());
        prop_assert!(report.groups().is_sorted_by(|a, b| a.bytes() >= b.bytes()));
    }
}
