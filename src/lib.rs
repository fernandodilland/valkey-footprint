//! Find out which key prefixes use the memory of a Valkey or Redis server, and
//! which keys never expire.
//!
//! A cache that grows without limit usually has one culprit: a family of keys
//! that somebody forgot to give an expiry. This crate groups keys by prefix and
//! adds up their memory, so the culprit stands out.
//!
//! ```
//! use std::time::Duration;
//! use valkey_footprint::{Expiry, Footprint, Key};
//!
//! let mut footprint = Footprint::new();
//! for id in 0..100 {
//!     footprint.add(&Key::new(format!("cart:{id}"), 2_000, Expiry::Never));
//!     let hour = Expiry::In(Duration::from_secs(3600));
//!     footprint.add(&Key::new(format!("session:{id}"), 300, hour));
//! }
//!
//! let report = footprint.report();
//! let largest = &report.groups()[0];
//! assert_eq!(largest.prefix(), "cart");
//! assert_eq!(largest.bytes(), 200_000);
//! assert_eq!(largest.never_expires(), 100);
//! ```
//!
//! # Scanning a server
//!
//! With the `client` feature, which is on by default, `scan` walks a whole
//! database with read-only commands:
//!
//! ```no_run
//! # #[cfg(feature = "client")] {
//! use valkey_footprint::{Footprint, ScanOptions, scan};
//!
//! let client = redis::Client::open("redis://127.0.0.1/")?;
//! let mut connection = client.get_connection()?;
//!
//! let mut footprint = Footprint::new();
//! scan(&mut connection, &ScanOptions::new(), &mut footprint)?;
//! print!("{}", footprint.report());
//! # }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! It uses `SCAN`, `MEMORY USAGE` and `PTTL`, in small batches with an optional
//! pause between them, so it does not block the server. The data of the keys is
//! never read.
//!
//! # Features
//!
//! - `client` (default): `scan` and the `valkey-footprint` program.
//! - `tls` (default): `rediss://` addresses.
//! - `serde`: `Serialize` for [`Report`].
//!
//! Without them there are no dependencies, and [`Footprint`] accepts keys from
//! any other source, such as a parsed RDB file.
#![cfg_attr(docsrs, feature(doc_cfg))]

mod footprint;
mod report;
#[cfg(feature = "client")]
mod scan;

pub use footprint::{Expiry, Footprint, Key};
pub use report::{Group, Report, format_bytes};
#[cfg(feature = "client")]
pub use scan::{ScanOptions, Scanned, scan};

#[cfg(all(doctest, feature = "client"))]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
