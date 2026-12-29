# valkey-footprint

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/valkey-footprint?style=social&logo=rust)](https://crates.io/crates/valkey-footprint)
[![crates.io downloads](https://img.shields.io/crates/d/valkey-footprint?style=social&logo=rust)](https://crates.io/crates/valkey-footprint)
[![docs.rs](https://img.shields.io/docsrs/valkey-footprint?style=social&logo=docsdotrs)](https://docs.rs/valkey-footprint)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/valkey-footprint/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/valkey-footprint/actions/workflows/ci.yml)

Découvrez quels préfixes de clés utilisent la mémoire d'un serveur
[Valkey](https://valkey.io) ou Redis, et quelles clés n'expirent jamais.

Un cache qui grossit sans limite a généralement un seul coupable : une famille de
clés à laquelle quelqu'un a oublié de donner une expiration. `valkey-footprint`
la fait ressortir.

```text
PREFIX         KEYS      MEMORY   SHARE     LARGEST  NEVER EXPIRES
cache          5000   941.4 KiB   52.5%       224 B              0
session        1200   525.0 KiB   29.3%       448 B              0
ranking           1   177.6 KiB    9.9%   177.6 KiB              1
cart            300   149.8 KiB    8.3%       528 B            300

6501 keys, 1.8 MiB, of which 327.4 KiB never expire
```

## En ligne de commande

```sh
cargo install valkey-footprint
valkey-footprint --depth 2 --top 10 redis://127.0.0.1/
```

Si l'adresse contient un mot de passe, transmettez-la plutôt dans la variable
d'environnement `VALKEY_URL`. Les adresses `rediss://` utilisent TLS.

## En tant que bibliothèque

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

`Footprint` accepte aussi des clés provenant de toute autre source, comme un
fichier RDB analysé.

## Sans risque à exécuter

- **En lecture seule.** Il utilise `SCAN`, `MEMORY USAGE` et `PTTL`, et ne lit
  jamais les données d'une clé. Un utilisateur disposant de
  `+scan +memory|usage +pttl %R~*` suffit.
- **Par petits lots**, avec une pause facultative (`--pause`), afin de ne pas
  bloquer les autres clients.
- **Mémoire bornée.** Au plus 10 000 préfixes sont suivis par défaut.

## Précision

Le serveur estime la taille des grandes collections à partir de cinq de leurs
éléments. `ScanOptions::samples(0)` les mesure tous. Le total est inférieur à la
mémoire utilisée par le processus du serveur, qui contient aussi des tampons, des
scripts et de la fragmentation. Dans un cluster, analysez chaque nœud primaire.

## Fonctionnalités

| Fonctionnalité | Par défaut | Ajoute |
|---|---|---|
| `client` | oui | `scan`, au moyen de la crate [`redis`](https://crates.io/crates/redis), et le programme |
| `tls` | oui | Les adresses `rediss://` |
| `serde` | non | `Serialize` pour `Report` |

## Version minimale de Rust prise en charge

Rust 1.88.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus.
Lisez d'abord [CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/valkey-footprint/discussions)
pour vos questions.

## Licence

[valkey-footprint](https://github.com/fernandodilland/valkey-footprint) est
distribué sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

Ce projet n'est pas affilié à Valkey ni à Redis.
