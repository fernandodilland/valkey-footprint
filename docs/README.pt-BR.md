# valkey-footprint

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/valkey-footprint?style=social&logo=rust)](https://crates.io/crates/valkey-footprint)
[![crates.io downloads](https://img.shields.io/crates/d/valkey-footprint?style=social&logo=rust)](https://crates.io/crates/valkey-footprint)
[![docs.rs](https://img.shields.io/docsrs/valkey-footprint?style=social&logo=docsdotrs)](https://docs.rs/valkey-footprint)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/valkey-footprint/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/valkey-footprint/actions/workflows/ci.yml)

Descubra quais prefixos de chave usam a memória de um servidor
[Valkey](https://valkey.io) ou Redis e quais chaves nunca expiram.

Um cache que cresce sem limite geralmente tem um culpado: uma família de chaves
para a qual alguém esqueceu de definir uma expiração. O `valkey-footprint` faz
com que ela salte aos olhos.

```text
PREFIX         KEYS      MEMORY   SHARE     LARGEST  NEVER EXPIRES
cache          5000   941.4 KiB   52.5%       224 B              0
session        1200   525.0 KiB   29.3%       448 B              0
ranking           1   177.6 KiB    9.9%   177.6 KiB              1
cart            300   149.8 KiB    8.3%       528 B            300

6501 keys, 1.8 MiB, of which 327.4 KiB never expire
```

## Pela linha de comando

```sh
cargo install valkey-footprint
valkey-footprint --depth 2 --top 10 redis://127.0.0.1/
```

Se o endereço contiver uma senha, passe-o na variável de ambiente `VALKEY_URL`.
Endereços `rediss://` usam TLS.

## Como biblioteca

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

`Footprint` também aceita chaves de qualquer outra fonte, como um arquivo RDB
já analisado.

## Seguro de executar

- **Somente leitura.** Ele usa `SCAN`, `MEMORY USAGE` e `PTTL`, e nunca lê os
  dados de uma chave. Um usuário com `+scan +memory|usage +pttl %R~*` é
  suficiente.
- **Em pequenos lotes**, com uma pausa opcional (`--pause`), para que outros
  clientes não sejam bloqueados.
- **Memória limitada.** Por padrão, no máximo 10.000 prefixos são rastreados.

## Precisão

O servidor estima o tamanho de coleções grandes a partir de cinco de seus
elementos. `ScanOptions::samples(0)` mede todos eles. O total é menor que a
memória usada pelo processo do servidor, que também guarda buffers, scripts e
fragmentação. Em um cluster, escaneie todos os nós primários.

## Features

| Feature | Padrão | O que adiciona |
|---|---|---|
| `client` | sim | `scan`, por meio do crate [`redis`](https://crates.io/crates/redis), e o programa |
| `tls` | sim | endereços `rediss://` |
| `serde` | não | `Serialize` para `Report` |

## Versão mínima de Rust suportada

Rust 1.88.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/valkey-footprint/discussions)
para perguntas.

## Licença

O [valkey-footprint](https://github.com/fernandodilland/valkey-footprint) é
distribuído sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

Este projeto não é afiliado ao Valkey nem ao Redis.
