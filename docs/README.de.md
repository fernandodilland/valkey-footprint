# valkey-footprint

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/valkey-footprint?style=social&logo=rust)](https://crates.io/crates/valkey-footprint)
[![crates.io downloads](https://img.shields.io/crates/d/valkey-footprint?style=social&logo=rust)](https://crates.io/crates/valkey-footprint)
[![docs.rs](https://img.shields.io/docsrs/valkey-footprint?style=social&logo=docsdotrs)](https://docs.rs/valkey-footprint)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/valkey-footprint/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/valkey-footprint/actions/workflows/ci.yml)

Finde heraus, welche Schlüsselpräfixe den Speicher eines
[Valkey](https://valkey.io)- oder Redis-Servers belegen und welche Schlüssel nie
ablaufen.

Ein Cache, der unbegrenzt wächst, hat meist einen Schuldigen: eine Familie von
Schlüsseln, bei denen jemand vergessen hat, einen Ablauf zu setzen.
`valkey-footprint` lässt sie ins Auge springen.

```text
PREFIX         KEYS      MEMORY   SHARE     LARGEST  NEVER EXPIRES
cache          5000   941.4 KiB   52.5%       224 B              0
session        1200   525.0 KiB   29.3%       448 B              0
ranking           1   177.6 KiB    9.9%   177.6 KiB              1
cart            300   149.8 KiB    8.3%       528 B            300

6501 keys, 1.8 MiB, of which 327.4 KiB never expire
```

## Von der Kommandozeile

```sh
cargo install valkey-footprint
valkey-footprint --depth 2 --top 10 redis://127.0.0.1/
```

Enthält die Adresse ein Passwort, übergib sie stattdessen in der
Umgebungsvariable `VALKEY_URL`. `rediss://`-Adressen verwenden TLS.

## Als Bibliothek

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

`Footprint` nimmt auch Schlüssel aus jeder anderen Quelle entgegen, etwa aus
einer geparsten RDB-Datei.

## Gefahrlos auszuführen

- **Nur lesend.** Es verwendet `SCAN`, `MEMORY USAGE` und `PTTL` und liest nie
  die Daten eines Schlüssels. Ein Benutzer mit
  `+scan +memory|usage +pttl %R~*` genügt.
- **In kleinen Batches**, mit optionaler Pause (`--pause`), sodass andere Clients
  nicht blockiert werden.
- **Begrenzter Speicher.** Standardmäßig werden höchstens 10.000 Präfixe erfasst.

## Genauigkeit

Der Server schätzt die Größe großer Collections anhand von fünf ihrer Elemente.
`ScanOptions::samples(0)` misst alle. Die Summe ist kleiner als der vom
Serverprozess belegte Speicher, der auch Puffer, Skripte und Fragmentierung
enthält. In einem Cluster scanne jeden Primary-Knoten.

## Features

| Feature | Standard | Ergänzt |
|---|---|---|
| `client` | ja | `scan`, über das Crate [`redis`](https://crates.io/crates/redis), und das Programm |
| `tls` | ja | `rediss://`-Adressen |
| `serde` | nein | `Serialize` für `Report` |

## Minimal unterstützte Rust-Version

Rust 1.88.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst
[CONTRIBUTING.md](../CONTRIBUTING.md) und nutze die
[Discussions](https://github.com/fernandodilland/valkey-footprint/discussions)
für Fragen.

## Lizenz

[valkey-footprint](https://github.com/fernandodilland/valkey-footprint) wird
unter der [MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

Dieses Projekt steht in keiner Verbindung zu Valkey oder Redis.
