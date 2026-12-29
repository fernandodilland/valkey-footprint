# valkey-footprint

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/valkey-footprint?style=social&logo=rust)](https://crates.io/crates/valkey-footprint)
[![crates.io downloads](https://img.shields.io/crates/d/valkey-footprint?style=social&logo=rust)](https://crates.io/crates/valkey-footprint)
[![docs.rs](https://img.shields.io/docsrs/valkey-footprint?style=social&logo=docsdotrs)](https://docs.rs/valkey-footprint)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/valkey-footprint/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/valkey-footprint/actions/workflows/ci.yml)

[Valkey](https://valkey.io) または Redis サーバーで、どのキープレフィックスがメモリを使っているか、どのキーに有効期限がないかを調べます。

際限なく肥大化するキャッシュには、たいてい原因が 1 つあります。誰かが有効期限を設定し忘れた一群のキーです。`valkey-footprint` はそれを目立たせます。

```text
PREFIX         KEYS      MEMORY   SHARE     LARGEST  NEVER EXPIRES
cache          5000   941.4 KiB   52.5%       224 B              0
session        1200   525.0 KiB   29.3%       448 B              0
ranking           1   177.6 KiB    9.9%   177.6 KiB              1
cart            300   149.8 KiB    8.3%       528 B            300

6501 keys, 1.8 MiB, of which 327.4 KiB never expire
```

## コマンドラインから使う

```sh
cargo install valkey-footprint
valkey-footprint --depth 2 --top 10 redis://127.0.0.1/
```

アドレスにパスワードが含まれる場合は、代わりに `VALKEY_URL` 環境変数で渡してください。`rediss://` アドレスでは TLS を使います。

## ライブラリとして使う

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

`Footprint` は、解析済みの RDB ファイルなど、他のソースから取得したキーも受け付けます。

## 安全に実行できます

- **読み取り専用です。** `SCAN`、`MEMORY USAGE`、`PTTL` を使い、キーのデータは読み取りません。`+scan +memory|usage +pttl %R~*` を持つユーザーで十分です。
- **小さなバッチで処理します。** 必要に応じて一時停止 (`--pause`) も挟めるため、他のクライアントをブロックしません。
- **メモリ使用量には上限があります。** デフォルトでは、追跡するプレフィックスは最大 10,000 個です。

## 精度

サーバーは、大きなコレクションのサイズを 5 個の要素から推定します。`ScanOptions::samples(0)` を指定すると、すべての要素を計測します。合計値は、サーバープロセスが使用するメモリより小さくなります。サーバープロセスは、バッファー、スクリプト、断片化の分も保持しているためです。クラスターでは、すべてのプライマリノードをスキャンしてください。

## フィーチャー

| フィーチャー | デフォルト | 追加されるもの |
|---|---|---|
| `client` | 有効 | [`redis`](https://crates.io/crates/redis) クレートを使う `scan` と、プログラム |
| `tls` | 有効 | `rediss://` アドレス |
| `serde` | 無効 | `Report` の `Serialize` |

## サポートする最小の Rust バージョン

Rust 1.88 です。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/valkey-footprint/discussions) をご利用ください。

## ライセンス

[valkey-footprint](https://github.com/fernandodilland/valkey-footprint) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

このプロジェクトは Valkey および Redis とは提携していません。
