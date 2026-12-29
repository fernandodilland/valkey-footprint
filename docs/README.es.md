# valkey-footprint

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/valkey-footprint?style=social&logo=rust)](https://crates.io/crates/valkey-footprint)
[![crates.io downloads](https://img.shields.io/crates/d/valkey-footprint?style=social&logo=rust)](https://crates.io/crates/valkey-footprint)
[![docs.rs](https://img.shields.io/docsrs/valkey-footprint?style=social&logo=docsdotrs)](https://docs.rs/valkey-footprint)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/valkey-footprint/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/valkey-footprint/actions/workflows/ci.yml)

Averigua qué prefijos de llaves usan la memoria de un servidor
[Valkey](https://valkey.io) o Redis, y qué llaves nunca expiran.

Un caché que crece sin límite suele tener un culpable: una familia de llaves a la
que alguien olvidó ponerle expiración. `valkey-footprint` la hace resaltar.

```text
PREFIX         KEYS      MEMORY   SHARE     LARGEST  NEVER EXPIRES
cache          5000   941.4 KiB   52.5%       224 B              0
session        1200   525.0 KiB   29.3%       448 B              0
ranking           1   177.6 KiB    9.9%   177.6 KiB              1
cart            300   149.8 KiB    8.3%       528 B            300

6501 keys, 1.8 MiB, of which 327.4 KiB never expire
```

## Desde la línea de comandos

```sh
cargo install valkey-footprint
valkey-footprint --depth 2 --top 10 redis://127.0.0.1/
```

Si la dirección contiene una contraseña, mejor pásala en la variable de entorno
`VALKEY_URL`. Las direcciones `rediss://` usan TLS.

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

`Footprint` también acepta llaves de cualquier otra fuente, como un archivo RDB ya
interpretado.

## Seguro de ejecutar

- **Solo lectura.** Usa `SCAN`, `MEMORY USAGE` y `PTTL`, y nunca lee los datos de
  una llave. Basta con un usuario con `+scan +memory|usage +pttl %R~*`.
- **En lotes pequeños**, con una pausa opcional (`--pause`), para no bloquear a
  otros clientes.
- **Memoria acotada.** De forma predeterminada se rastrean como máximo 10,000
  prefijos.

## Precisión

El servidor estima el tamaño de las colecciones grandes a partir de cinco de sus
elementos. `ScanOptions::samples(0)` los mide todos. El total es menor que la
memoria que usa el proceso del servidor, que además contiene búferes, scripts y
fragmentación. En un clúster, escanea todos los nodos primarios.

## Opciones

| Opción | Predeterminada | Agrega |
|---|---|---|
| `client` | sí | `scan`, mediante la biblioteca [`redis`](https://crates.io/crates/redis), y el programa |
| `tls` | sí | Direcciones `rediss://` |
| `serde` | no | `Serialize` para `Report` |

## Versión mínima de Rust

Rust 1.88.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero
lee [CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/valkey-footprint/discussions) para las preguntas.

## Licencia

[valkey-footprint](https://github.com/fernandodilland/valkey-footprint) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

Este proyecto no tiene relación con Valkey ni con Redis.
