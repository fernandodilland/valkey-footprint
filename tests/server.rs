//! Scans a real server.
//!
//! ```sh
//! VALKEY_SERVER=/usr/bin/valkey-server cargo test --test server -- --ignored
//! ```
mod support;

use std::process::Command;
use support::Server;
use valkey_footprint::{Footprint, ScanOptions, scan};

fn fill(server: &mut Server) {
    for i in 0..1500 {
        server.send(&["SET", &format!("page:{i}"), &"x".repeat(400), "EX", "600"]);
    }
    for i in 0..300 {
        server.send(&["RPUSH", &format!("cart:{i}"), &"y".repeat(3000), "z"]);
    }
    server.send(&["SET", "counter", "1"]);
}

#[test]
#[ignore = "needs a server"]
fn finds_every_key_and_agrees_with_the_server() {
    let mut server = Server::start();
    fill(&mut server);
    let mut connection = redis::Client::open(server.url())
        .unwrap()
        .get_connection()
        .unwrap();

    let mut footprint = Footprint::new();
    let scanned = scan(
        &mut connection,
        &ScanOptions::new().batch(100),
        &mut footprint,
    )
    .unwrap();
    assert!(scanned.complete);
    assert_eq!((scanned.keys, scanned.vanished), (1801, 0));

    let report = footprint.report();
    let find = |p: &str| report.groups().iter().find(|g| g.prefix() == p).unwrap();
    assert_eq!(
        (find("page").keys(), find("page").never_expires()),
        (1500, 0)
    );
    assert!(find("page").longest_expiry().unwrap().as_secs() <= 600);
    assert_eq!(
        (find("cart").keys(), find("cart").never_expires()),
        (300, 300)
    );
    assert_eq!(find("").keys(), 1);

    // The server's own figures, one key at a time.
    let mut measure = redis::pipe();
    for i in 0..300 {
        measure.cmd("MEMORY").arg("USAGE").arg(format!("cart:{i}"));
    }
    let sizes: Vec<u64> = measure.query(&mut connection).unwrap();
    assert_eq!(find("cart").bytes(), sizes.iter().sum::<u64>());
    assert_eq!(Some(find("cart").largest()), sizes.into_iter().max());
}

#[test]
#[ignore = "needs a server"]
fn a_scan_can_be_narrowed_and_cut_short() {
    let mut server = Server::start();
    fill(&mut server);
    let mut connection = redis::Client::open(server.url())
        .unwrap()
        .get_connection()
        .unwrap();

    let mut carts = Footprint::new();
    scan(
        &mut connection,
        &ScanOptions::new().pattern("cart:*"),
        &mut carts,
    )
    .unwrap();
    assert_eq!(carts.report().keys(), 300);

    let options = ScanOptions::new().batch(50).limit(100);
    let sample = scan(&mut connection, &options, &mut Footprint::new()).unwrap();
    assert!(!sample.complete);
    assert!((100..400).contains(&sample.keys), "{}", sample.keys);
}

#[test]
#[ignore = "needs a server"]
fn the_documented_permissions_are_enough() {
    let mut server = Server::start();
    fill(&mut server);
    let rules = [
        "reset",
        "on",
        ">secret",
        "+scan",
        "+memory|usage",
        "+pttl",
        "%R~*",
    ];
    server.send(&[&["ACL", "SETUSER", "reader"][..], &rules].concat());
    let url = server.url().replace("redis://", "redis://reader:secret@");

    let output = Command::new(env!("CARGO_BIN_EXE_valkey-footprint"))
        .args(["--top", "1"])
        .env("VALKEY_URL", url)
        .output()
        .unwrap();
    let table = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(table.contains("1801 keys"), "{table}");
    assert!(table.contains("… and 2 more prefixes"), "{table}");
}

#[test]
#[ignore = "needs a server"]
fn errors_do_not_reveal_the_password() {
    let server = Server::start();
    let url = server.url().replace("redis://", "redis://nobody:hunter2@");
    let output = Command::new(env!("CARGO_BIN_EXE_valkey-footprint"))
        .arg(url)
        .output()
        .unwrap();
    assert!(!output.status.success());
    let message = String::from_utf8(output.stderr).unwrap();
    assert!(
        message.starts_with("error: ") && !message.contains("hunter2"),
        "{message}"
    );
}
