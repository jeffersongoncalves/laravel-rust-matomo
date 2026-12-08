![Laravel Rust Matomo](banners/laravel-rust-matomo.png)

# Laravel Rust Matomo

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-matomo?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-matomo/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-matomo/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-matomo/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-matomo?style=flat-square)](LICENSE.md)

[Matomo tracking code](https://matomo.org) for [Laravel for Rust](https://laravel.com/rust), with its settings stored in the database: change them without a deploy.

Rust port of [jeffersongoncalves/laravel-matomo](https://github.com/jeffersongoncalves/laravel-matomo). The settings live in the same `settings` rows (group `matomo`), through [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings), so a PHP app and a Rust app can share them.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-matomo = "0.1"
jeffersongoncalves-laravel-rust-settings = "0.1"
```

Register the settings provider (it creates the `settings` table):

```rust
providers.add(laravel_rust_settings::SettingsServiceProvider);
```

## Usage

```rust
use laravel_rust_matomo::MatomoSettings;

laravel_rust_settings::save(&MatomoSettings {
    host_analytics: "analytics.example.com".into(),
    site_id: "3".into(),
    ..MatomoSettings::default()
})
.await?;

// in your layout's <head>; "" without a host
let matomo = laravel_rust_matomo::render().await?;
```

`render` adds the request's CSP nonce (`laravel::view::csp_nonce()`, set by [laravel-rust-security-headers](https://github.com/jeffersongoncalves/laravel-rust-security-headers)). `script(&settings, nonce)` renders from given settings.

## Settings

| Setting | Default | Meaning |
|---|---|---|
| `domains` | `""` | Comma-separated `setDomains` list. Empty = not set. |
| `site_id` | `"1"` | Matomo site ID. |
| `file` | `"matomo.php"` | Tracker endpoint, relative to the host. |
| `script` | `"matomo.js"` | Tracker script, relative to the host. |
| `host_analytics` | `""` | Matomo host without scheme (`analytics.example.com`). Empty renders nothing. |

Missing rows read as the defaults above (the PHP settings migration's values).

## Errors

`render` fails when the settings can't be read.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
