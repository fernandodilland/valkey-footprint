use crate::{Expiry, Footprint, Key};
use redis::{ConnectionLike, RedisResult};
use std::{thread::sleep, time::Duration};

/// How to walk the database.
#[cfg_attr(docsrs, doc(cfg(feature = "client")))]
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use = "options do nothing until they are given to `scan`"]
pub struct ScanOptions {
    pattern: Option<String>,
    batch: usize,
    pause: Duration,
    samples: usize,
    limit: Option<u64>,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            pattern: None,
            batch: 500,
            pause: Duration::ZERO,
            samples: 5,
            limit: None,
        }
    }
}

impl ScanOptions {
    /// Scans the whole database without pauses.
    pub fn new() -> Self {
        Self::default()
    }

    /// Only looks at keys that match a pattern, such as `cart:*`.
    pub fn pattern(mut self, pattern: impl Into<String>) -> Self {
        self.pattern = Some(pattern.into());
        self
    }

    /// Roughly how many keys to ask for at a time, at least one. The default is
    /// 500.
    pub fn batch(mut self, keys: usize) -> Self {
        self.batch = keys.max(1);
        self
    }

    /// How long to rest between batches, to leave more room for other clients.
    pub fn pause(mut self, pause: Duration) -> Self {
        self.pause = pause;
        self
    }

    /// How many elements of a list, set, hash, sorted set or stream to measure
    /// when estimating its size. The default is 5, like the server's. Zero
    /// measures all of them, which is exact but slow for large keys.
    pub fn samples(mut self, elements: usize) -> Self {
        self.samples = elements;
        self
    }

    /// Stops after about this many keys. The keys come in no particular order,
    /// so the result is a sample of the database.
    pub fn limit(mut self, keys: u64) -> Self {
        self.limit = Some(keys);
        self
    }
}

/// What [`scan`] went through.
#[cfg_attr(docsrs, doc(cfg(feature = "client")))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Scanned {
    /// The keys that were added.
    pub keys: u64,
    /// The keys that disappeared before they could be measured.
    pub vanished: u64,
    /// Whether the scan reached the end instead of stopping at the limit.
    pub complete: bool,
}

/// Adds the keys of a database to `footprint`.
///
/// Only `SCAN`, `MEMORY USAGE` and `PTTL` are used, so the user needs no more
/// than `+scan +memory|usage +pttl %R~*`. None of them counts as an access that
/// would keep a key from being evicted.
///
/// Keys that are created or deleted during the scan may or may not be included,
/// and `SCAN` may report a key twice while the server resizes its tables, so
/// treat the result as a close estimate. In a cluster, scan every primary node.
///
/// # Errors
///
/// Returns the first error reported by the server or the connection. What was
/// added until then stays in `footprint`.
#[cfg_attr(docsrs, doc(cfg(feature = "client")))]
pub fn scan(
    connection: &mut impl ConnectionLike,
    options: &ScanOptions,
    footprint: &mut Footprint,
) -> RedisResult<Scanned> {
    let mut scanned = Scanned {
        keys: 0,
        vanished: 0,
        complete: false,
    };
    let mut cursor = 0_u64;
    loop {
        let mut command = redis::cmd("SCAN");
        command.arg(cursor).arg("COUNT").arg(options.batch);
        if let Some(pattern) = &options.pattern {
            command.arg("MATCH").arg(pattern);
        }
        let (next, names): (u64, Vec<Vec<u8>>) = command.query(connection)?;

        if !names.is_empty() {
            let mut measure = redis::pipe();
            for name in &names {
                measure
                    .cmd("MEMORY")
                    .arg("USAGE")
                    .arg(name)
                    .arg("SAMPLES")
                    .arg(options.samples);
                measure.cmd("PTTL").arg(name);
            }
            let measures: Vec<Option<i64>> = measure.query(connection)?;
            for (name, measured) in names.into_iter().zip(measures.chunks(2)) {
                match key(name, measured) {
                    Some(key) => {
                        footprint.add(&key);
                        scanned.keys += 1;
                    }
                    None => scanned.vanished += 1,
                }
            }
        }

        if next == 0 {
            scanned.complete = true;
            return Ok(scanned);
        }
        if options.limit.is_some_and(|limit| scanned.keys >= limit) {
            return Ok(scanned);
        }
        cursor = next;
        sleep(options.pause);
    }
}

/// Interprets `MEMORY USAGE` and `PTTL`. Both have a value for missing keys.
fn key(name: Vec<u8>, measured: &[Option<i64>]) -> Option<Key> {
    let [Some(bytes), Some(ttl)] = *measured else {
        return None;
    };
    let expiry = match ttl {
        -1 => Expiry::Never,
        ttl => Expiry::In(Duration::from_millis(ttl.try_into().ok()?)),
    };
    Some(Key::new(name, bytes.try_into().ok()?, expiry))
}
