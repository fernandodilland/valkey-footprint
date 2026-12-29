# valkey-footprint

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/valkey-footprint?style=social&logo=rust)](https://crates.io/crates/valkey-footprint)
[![crates.io downloads](https://img.shields.io/crates/d/valkey-footprint?style=social&logo=rust)](https://crates.io/crates/valkey-footprint)
[![docs.rs](https://img.shields.io/docsrs/valkey-footprint?style=social&logo=docsdotrs)](https://docs.rs/valkey-footprint)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/valkey-footprint/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/valkey-footprint/actions/workflows/ci.yml)

Find out which key prefixes use the memory of a [Valkey](https://valkey.io) or
Redis server, and which keys never expire.

A cache that grows without limit usually has one culprit: a family of keys that
somebody forgot to give an expiry. `valkey-footprint` makes it stand out.

```text
PREFIX         KEYS      MEMORY   SHARE     LARGEST  NEVER EXPIRES
cache          5000   941.4 KiB   52.5%       224 B              0
session        1200   525.0 KiB   29.3%       448 B              0
ranking           1   177.6 KiB    9.9%   177.6 KiB              1
cart            300   149.8 KiB    8.3%       528 B            300

6501 keys, 1.8 MiB, of which 327.4 KiB never expire
```

## From the command line

```sh
cargo install valkey-footprint
valkey-footprint --depth 2 --top 10 redis://127.0.0.1/
```

If the address contains a password, pass it in the `VALKEY_URL` environment
variable instead. `rediss://` addresses use TLS.

## As a library

```sh
cargo add valkey-footprint
```

```rust,no_run
use valkey_footprint::{Footprint, ScanOptions, scan};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut connection = redis::Client::open("redis://127.0.0.1/")?.get_connection()?;

    let mut footprint = Footprint::new().depth(2);
    scan(&mut connection, &ScanOptions::new(), &mut footprint)?;

    for group in footprint.report().groups() {
        if group.never_expires() > 0 {
            println!("{}: {} keys never expire", group.prefix(), group.never_expires());
        }
    }
    Ok(())
}
```

`Footprint` also accepts keys from any other source, such as a parsed RDB file.

## Safe to run

- **Read-only.** It uses `SCAN`, `MEMORY USAGE` and `PTTL`, and never reads the
  data of a key. A user with `+scan +memory|usage +pttl %R~*` is enough.
- **In small batches**, with an optional pause (`--pause`), so other clients are
  not blocked.
- **Bounded memory.** At most 10,000 prefixes are tracked by default.

## Accuracy

The server estimates the size of large collections from five of their elements.
`ScanOptions::samples(0)` measures all of them. The total is lower than the
memory used by the server process, which also holds buffers, scripts and
fragmentation. In a cluster, scan every primary node.

## Features

| Feature | Default | Adds |
|---|---|---|
| `client` | yes | `scan`, through the [`redis`](https://crates.io/crates/redis) crate, and the program |
| `tls` | yes | `rediss://` addresses |
| `serde` | no | `Serialize` for `Report` |

## Minimum supported Rust version

Rust 1.88.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/valkey-footprint/discussions) for questions.

## License

[valkey-footprint](https://github.com/fernandodilland/valkey-footprint) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

This project is not affiliated with Valkey or Redis.
