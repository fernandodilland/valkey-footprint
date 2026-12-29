# valkey-footprint

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/valkey-footprint?style=social&logo=rust)](https://crates.io/crates/valkey-footprint)
[![crates.io downloads](https://img.shields.io/crates/d/valkey-footprint?style=social&logo=rust)](https://crates.io/crates/valkey-footprint)
[![docs.rs](https://img.shields.io/docsrs/valkey-footprint?style=social&logo=docsdotrs)](https://docs.rs/valkey-footprint)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/valkey-footprint/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/valkey-footprint/actions/workflows/ci.yml)

找出哪些键前缀占用了 [Valkey](https://valkey.io) 或 Redis 服务器的内存，以及哪些键永不过期。

无限增长的缓存通常有一个罪魁祸首：某一类键，有人忘了给它们设置过期时间。`valkey-footprint` 能让它一目了然。

```text
PREFIX         KEYS      MEMORY   SHARE     LARGEST  NEVER EXPIRES
cache          5000   941.4 KiB   52.5%       224 B              0
session        1200   525.0 KiB   29.3%       448 B              0
ranking           1   177.6 KiB    9.9%   177.6 KiB              1
cart            300   149.8 KiB    8.3%       528 B            300

6501 keys, 1.8 MiB, of which 327.4 KiB never expire
```

## 在命令行中使用

```sh
cargo install valkey-footprint
valkey-footprint --depth 2 --top 10 redis://127.0.0.1/
```

如果地址中包含密码，请改用 `VALKEY_URL` 环境变量传入。`rediss://` 地址使用 TLS。

## 作为库使用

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

`Footprint` 也接受来自任何其他来源的键，例如解析后的 RDB 文件。

## 可以放心运行

- **只读**。它使用 `SCAN`、`MEMORY USAGE` 和 `PTTL`，从不读取键中的数据。一个拥有 `+scan +memory|usage +pttl %R~*` 权限的用户就足够了。
- **小批量执行**，并可选择在批次间暂停（`--pause`），因此不会阻塞其他客户端。
- **内存占用有上限**。默认最多跟踪 10,000 个前缀。

## 准确性

对于大型集合，服务器根据其中五个元素估算大小。`ScanOptions::samples(0)` 会测量全部元素。总量会低于服务器进程实际使用的内存，因为进程还持有缓冲区、脚本和内存碎片。在集群中，请扫描每个主节点。

## Features

| Feature | 默认启用 | 添加的内容 |
|---|---|---|
| `client` | 是 | 基于 [`redis`](https://crates.io/crates/redis) crate 的 `scan`，以及命令行程序 |
| `tls` | 是 | `rediss://` 地址 |
| `serde` | 否 | 为 `Report` 实现 `Serialize` |

## 最低支持的 Rust 版本

Rust 1.88。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/valkey-footprint/discussions) 提问。

## 许可证

[valkey-footprint](https://github.com/fernandodilland/valkey-footprint) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。

本项目与 Valkey 或 Redis 没有任何关联。
