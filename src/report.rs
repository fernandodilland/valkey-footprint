use std::{fmt, time::Duration};

/// The keys that share a prefix.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Group {
    pub(crate) prefix: String,
    pub(crate) keys: u64,
    pub(crate) bytes: u64,
    pub(crate) never_expires: u64,
    pub(crate) never_expires_bytes: u64,
    pub(crate) largest: u64,
    #[cfg_attr(feature = "serde", serde(rename = "longest_expiry_seconds"))]
    #[cfg_attr(feature = "serde", serde(serialize_with = "seconds"))]
    pub(crate) longest_expiry: Option<Duration>,
    pub(crate) overflow: bool,
}

#[cfg(feature = "serde")]
#[allow(clippy::ref_option)]
fn seconds<S: serde::Serializer>(time: &Option<Duration>, s: S) -> Result<S::Ok, S::Error> {
    serde::Serialize::serialize(&time.map(|t| t.as_secs()), s)
}

impl Group {
    /// The prefix, without the separator that follows it. Empty for keys without
    /// one. Bytes that are not valid UTF-8 are written as `\x00`.
    #[must_use]
    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    /// How many keys there are.
    #[must_use]
    pub fn keys(&self) -> u64 {
        self.keys
    }

    /// The memory they use, in bytes.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        self.bytes
    }

    /// How many keys never expire.
    #[must_use]
    pub fn never_expires(&self) -> u64 {
        self.never_expires
    }

    /// The memory used by the keys that never expire, in bytes.
    #[must_use]
    pub fn never_expires_bytes(&self) -> u64 {
        self.never_expires_bytes
    }

    /// The memory used by the largest key, in bytes.
    #[must_use]
    pub fn largest(&self) -> u64 {
        self.largest
    }

    /// The longest time that a key still has left, or `None` if none expires.
    #[must_use]
    pub fn longest_expiry(&self) -> Option<Duration> {
        self.longest_expiry
    }

    /// Whether this group collects the prefixes beyond
    /// [`Footprint::max_groups`](crate::Footprint::max_groups).
    #[must_use]
    pub fn is_overflow(&self) -> bool {
        self.overflow
    }

    fn label(&self) -> &str {
        match (self.overflow, self.prefix.as_str()) {
            (true, _) => "(other prefixes)",
            (false, "") => "(no prefix)",
            (false, prefix) => prefix,
        }
    }
}

/// The memory used by every prefix.
///
/// Its [`Display`](fmt::Display) form is a table for people. Use `{:.20}` to
/// limit it to the first 20 prefixes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Report {
    pub(crate) groups: Vec<Group>,
}

impl Report {
    /// The prefixes, with the one that uses most memory first.
    #[must_use]
    pub fn groups(&self) -> &[Group] {
        &self.groups
    }

    /// How many keys there are in total.
    #[must_use]
    pub fn keys(&self) -> u64 {
        self.groups.iter().map(Group::keys).sum()
    }

    /// The memory used by all keys, in bytes.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        self.groups.iter().map(Group::bytes).sum()
    }

    /// The memory used by keys that never expire, in bytes.
    #[must_use]
    pub fn never_expires_bytes(&self) -> u64 {
        self.groups.iter().map(Group::never_expires_bytes).sum()
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let shown = &self.groups[..self.groups.len().min(f.precision().unwrap_or(usize::MAX))];
        // Control characters in a key must not reach the terminal.
        let label = |g: &Group| g.label().replace(|c: char| c.is_control(), "\u{fffd}");
        let widest = shown
            .iter()
            .map(|g| label(g).chars().count())
            .max()
            .unwrap_or(0)
            .max(6);
        let total = self.bytes().max(1);
        writeln!(
            f,
            "{:<widest$}  {:>10}  {:>10}  {:>6}  {:>10}  {:>13}",
            "PREFIX", "KEYS", "MEMORY", "SHARE", "LARGEST", "NEVER EXPIRES"
        )?;
        for group in shown {
            writeln!(
                f,
                "{:<widest$}  {:>10}  {:>10}  {:>5.1}%  {:>10}  {:>13}",
                label(group),
                group.keys,
                format_bytes(group.bytes),
                group.bytes as f64 * 100.0 / total as f64,
                format_bytes(group.largest),
                group.never_expires,
            )?;
        }
        if shown.len() < self.groups.len() {
            writeln!(f, "… and {} more prefixes", self.groups.len() - shown.len())?;
        }
        writeln!(
            f,
            "\n{} keys, {}, of which {} never expire",
            self.keys(),
            format_bytes(self.bytes()),
            format_bytes(self.never_expires_bytes())
        )
    }
}

/// Writes an amount of memory for people.
///
/// ```
/// use valkey_footprint::format_bytes;
///
/// assert_eq!(format_bytes(512), "512 B");
/// assert_eq!(format_bytes(1_572_864), "1.5 MiB");
/// ```
#[must_use]
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64 / 1024.0;
    let mut unit = 0;
    // Compare the rounded value, so that 1023.99 KiB is written as 1.0 MiB.
    while value >= 1023.95 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}
