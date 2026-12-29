use crate::{Group, Report};
use std::{collections::HashMap, fmt::Write as _, time::Duration};

/// When a key disappears on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(clippy::exhaustive_enums)]
pub enum Expiry {
    /// It stays until somebody deletes it.
    Never,
    /// After this time.
    In(Duration),
}

/// One key of the database.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Key {
    name: Vec<u8>,
    bytes: u64,
    expiry: Expiry,
}

impl Key {
    /// Describes a key by its name, the memory it uses and when it expires.
    #[must_use]
    pub fn new(name: impl Into<Vec<u8>>, bytes: u64, expiry: Expiry) -> Self {
        Self {
            name: name.into(),
            bytes,
            expiry,
        }
    }
}

/// Running totals of a prefix.
#[derive(Debug, Clone, Copy, Default)]
struct Totals {
    keys: u64,
    bytes: u64,
    never_expires: u64,
    never_expires_bytes: u64,
    largest: u64,
    longest: Duration,
}

/// Adds up keys by prefix.
///
/// The prefix of a key is made of its first segments, separated by `:`. The last
/// segment is never part of it, because it names the individual key: `cart:12`
/// belongs to `cart`, while `cart` alone belongs to the group without prefix.
///
/// At most 10,000 prefixes are tracked, which keeps memory use bounded even if
/// the keys have no common structure. Further prefixes are added to a group of
/// their own; see [`Group::is_overflow`].
#[derive(Debug, Clone)]
pub struct Footprint {
    separator: u8,
    depth: usize,
    max_groups: usize,
    groups: HashMap<Vec<u8>, Totals>,
    overflow: Totals,
}

impl Default for Footprint {
    fn default() -> Self {
        Self {
            separator: b':',
            depth: 1,
            max_groups: 10_000,
            groups: HashMap::new(),
            overflow: Totals::default(),
        }
    }
}

impl Footprint {
    /// Groups by the first segment.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The character between segments. The default is `:`. Characters outside
    /// ASCII are ignored.
    #[must_use]
    pub fn separator(mut self, separator: char) -> Self {
        if let Ok(separator @ 0..=127) = u8::try_from(separator) {
            self.separator = separator;
        }
        self
    }

    /// How many segments make up a prefix, at least one. The default is 1.
    ///
    /// ```
    /// use valkey_footprint::{Expiry, Footprint, Key};
    ///
    /// let mut footprint = Footprint::new().depth(2);
    /// footprint.add(&Key::new("shop:cart:12", 100, Expiry::Never));
    /// assert_eq!(footprint.report().groups()[0].prefix(), "shop:cart");
    /// ```
    #[must_use]
    pub fn depth(mut self, segments: usize) -> Self {
        self.depth = segments.max(1);
        self
    }

    /// How many prefixes to track at most. The default is 10,000.
    #[must_use]
    pub fn max_groups(mut self, max_groups: usize) -> Self {
        self.max_groups = max_groups;
        self
    }

    /// Adds a key.
    pub fn add(&mut self, key: &Key) {
        let prefix = self.prefix(&key.name);
        let totals = if let Some(totals) = self.groups.get_mut(prefix) {
            totals
        } else if self.groups.len() < self.max_groups {
            self.groups.entry(prefix.to_vec()).or_default()
        } else {
            &mut self.overflow
        };
        totals.keys += 1;
        totals.bytes += key.bytes;
        totals.largest = totals.largest.max(key.bytes);
        match key.expiry {
            Expiry::Never => {
                totals.never_expires += 1;
                totals.never_expires_bytes += key.bytes;
            }
            Expiry::In(time) => totals.longest = totals.longest.max(time),
        }
    }

    /// Everything added so far, with the prefix that uses most memory first.
    #[must_use]
    pub fn report(&self) -> Report {
        let group = |prefix: String, t: &Totals, overflow| Group {
            prefix,
            keys: t.keys,
            bytes: t.bytes,
            never_expires: t.never_expires,
            never_expires_bytes: t.never_expires_bytes,
            largest: t.largest,
            longest_expiry: (t.keys > t.never_expires).then_some(t.longest),
            overflow,
        };
        let mut groups: Vec<_> = self
            .groups
            .iter()
            .map(|(prefix, totals)| group(readable(prefix), totals, false))
            .collect();
        if self.overflow.keys > 0 {
            groups.push(group(String::new(), &self.overflow, true));
        }
        groups.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.prefix.cmp(&b.prefix)));
        Report { groups }
    }

    fn prefix<'a>(&self, name: &'a [u8]) -> &'a [u8] {
        let ends = name
            .iter()
            .enumerate()
            .filter(|(_, b)| **b == self.separator);
        let end = ends.take(self.depth).last().map_or(0, |(i, _)| i);
        &name[..end]
    }
}

/// Text as it is, and `\x00` for bytes that are not valid UTF-8.
fn readable(prefix: &[u8]) -> String {
    let mut out = String::with_capacity(prefix.len());
    for chunk in prefix.utf8_chunks() {
        out.push_str(chunk.valid());
        for byte in chunk.invalid() {
            let _ = write!(out, "\\x{byte:02x}");
        }
    }
    out
}

impl<'a> Extend<&'a Key> for Footprint {
    fn extend<I: IntoIterator<Item = &'a Key>>(&mut self, keys: I) {
        keys.into_iter().for_each(|key| self.add(key));
    }
}
