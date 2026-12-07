![Laravel Rust CCPA Notices](banners/laravel-rust-ccpa-notices.png)

# Laravel Rust CCPA Notices

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-ccpa-notices?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-ccpa-notices/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-ccpa-notices/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-ccpa-notices/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-ccpa-notices?style=flat-square)](LICENSE.md)

CCPA/CPRA notices for [Laravel for Rust](https://laravel.com/rust): register each business or commercial purpose with the [laravel-rust-ccpa](https://github.com/jeffersongoncalves/laravel-rust-ccpa) models it uses, and get everything the privacy policy must disclose (Cal. Civ. Code §1798.130(a)(5); CCPA Regulations §7011): the categories of personal information collected, sensitive, sold and shared, and per purpose its sources, recipients and retention. The privacy policy, the notice at collection (§7012) and the opt-out links (§1798.135(a)) render as HTML in English or Spanish.

Rust port of [jeffersongoncalves/laravel-ccpa-notices](https://github.com/jeffersongoncalves/laravel-ccpa-notices).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.
>
> This crate gives you tooling. It does not make you compliant on its own: have the generated texts reviewed.

## Installation

```toml
[dependencies]
laravel-rust-ccpa = { git = "https://github.com/jeffersongoncalves/laravel-rust-ccpa" }
laravel-rust-ccpa-notices = { git = "https://github.com/jeffersongoncalves/laravel-rust-ccpa-notices" }
```

```rust
providers.add(CcpaServiceProvider::new().model(/* columns with pi_category, sold, shared */));
providers.add(laravel_rust_ccpa_notices::CcpaNoticesServiceProvider); // migration + ccpa:notices
```

| Env | Default | |
|---|---|---|
| `CCPA_BUSINESS_NAME` | `APP_NAME` | The business, as the policy names it |
| `CCPA_BUSINESS_CONTACT` | | Email or address for requests |
| `CCPA_TOLL_FREE_NUMBER` | | Required unless you only operate online with a direct relationship (§1798.130(a)(1)) |

## Usage

```rust
use laravel_rust_ccpa_notices::{self as notices, Activity, Links, Locale, Recipient};

notices::register(Activity {
    name: "Orders".into(),
    purpose: "Deliver purchases".into(),
    models: vec!["Customer".into()],               // its declared columns join in
    sources: vec!["Directly from you".into()],
    recipients: vec![Recipient { name: "ShipFast".into(), role: Some("service_provider".into()) }],
    retention: Some("7 years".into()),
    ..Activity::default()
}).await?;

let links = Links { requests: Some("/privacy/requests"), opt_out: Some("/do-not-sell"), limit: Some("/limit"), policy: Some("/privacy") };
notices::privacy_policy(Locale::En, links).await?;        // <article class="ccpa-privacy-policy">
notices::notice_at_collection(Locale::Es, links).await?;  // <aside class="ccpa-notice-at-collection">
notices::opt_out_links(Locale::En, links);                // only the links you must post
notices::sells_or_shares();                               // post "Do Not Sell or Share"
notices::collects_sensitive();                            // post "Limit the Use"
notices::export().await?;                                 // JSON: business, categories, sensitive, sold, shared, activities
```

```bash
your-app ccpa:notices          # table + warnings about the links you must post
your-app ccpa:notices --json
```

Recipient roles: `service_provider`, `contractor`, `third_party`.

## Errors

Every async function returns `laravel::Result` (query errors). Differences from the PHP package: no Blade components (the functions return HTML strings, escaped); dates in the policy are `m/d/Y` in UTC.

## Testing

```bash
cargo test
```

On Windows, run the database tests in Docker (`rust:1`); SQLite paths on `D:\` trip the test database.

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
