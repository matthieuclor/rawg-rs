# rawg-rs

Async Rust client for the [RAWG Video Games Database](https://rawg.io/apidocs) API, with typed responses and a single error type.

## Features

- Every endpoint of the API (30 endpoints): games, additions, series, parent games, development team, screenshots, stores, achievements, trailers, Reddit, suggestions, Twitch, YouTube, creators, creator roles, developers, publishers, genres, platforms, parent platforms, stores, tags
- Resource-oriented API: `client.games().list(&query)`, `client.game("portal-2").screenshots(&query)`
- Detail endpoints take a numeric id or a slug
- Release dates as `chrono::NaiveDate`, counts that RAWG sometimes sends as strings normalized to `u64`
- Image helpers to ask RAWG for resized or cropped images
- Configurable timeout, dedicated rate limit error with `Retry-After`
- `reqwest` with `rustls`, no OpenSSL, and no `reqwest` type in the public API

## Installation

The crate is not published on crates.io yet. Add it from Git:

```toml
[dependencies]
rawg-rs = { git = "https://github.com/matthieuclor/rawg-rs" }
```

or from a local checkout:

```bash
cargo add --path ../rawg-rs
```

The client is async and needs a Tokio runtime.

## Authentication

Create an account on RAWG, then copy your API key from [rawg.io/apidocs](https://rawg.io/apidocs). RAWG only accepts the key as a `key` query parameter, so the client adds it to every request. Network errors are stripped of their URL so the key does not end up in logs.

Never commit this key. Load it from the environment instead.

## Usage

```rust,no_run
use std::time::Duration;

use rawg_rs::{Client, GamesQuery, ListQuery, resized_image};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new(std::env::var("RAWG_API_KEY")?).timeout(Duration::from_secs(10));

    let page = client.games().list(&GamesQuery::search("zelda")).await?;
    println!("{} results", page.count);

    for game in &page.results {
        println!("{} ({:?})", game.name, game.released);
    }

    let game = client.game("the-legend-of-zelda-a-link-to-the-past").details().await?;
    println!("{:?}, metacritic {:?}", game.description_raw, game.metacritic);

    if let Some(image) = &game.background_image {
        println!("{}", resized_image(image, 640));
    }

    let screenshots = client.game(game.id).screenshots(&ListQuery::default()).await?;
    println!("{} screenshots", screenshots.count);

    Ok(())
}
```

## API

Each resource is reached through a lightweight handle borrowed from the `Client`:

| Handle | Methods |
| --- | --- |
| `client.games()` | `list` |
| `client.game(id)` | `details`, `additions`, `development_team`, `game_series`, `parent_games`, `screenshots`, `stores`, `achievements`, `trailers`, `reddit`, `suggested`, `twitch`, `youtube` |
| `client.creators()` | `list`, `roles` |
| `client.platforms()` | `list`, `parents` |
| `client.developers()`, `client.publishers()`, `client.genres()`, `client.stores()`, `client.tags()` | `list` |
| `client.creator(id)`, `client.developer(id)`, `client.publisher(id)`, `client.genre(id)`, `client.platform(id)`, `client.store(id)`, `client.tag(id)` | `details` |

`id` is anything that converts into `Id`: a `u64` or a slug (`&str`, `String`).

Lists return `Page<T>` with `count`, `next`, `previous` and `results`. They take a `ListQuery` (`page`, `page_size`, `ordering`, all optional). `games().list` takes a `GamesQuery` with every filter of the API:

```rust,no_run
# async fn example(client: rawg_rs::Client) -> Result<(), rawg_rs::Error> {
use rawg_rs::{GamesQuery, ListQuery};

let query = GamesQuery {
    parent_platforms: Some("7".to_string()),
    dates: Some("1990-01-01,1999-12-31".to_string()),
    ordering: Some("-metacritic".to_string()),
    page_size: Some(40),
    ..GamesQuery::default()
};
let games = client.games().list(&query).await?;

let platforms = client.platforms().parents(&ListQuery::page(1)).await?;
# Ok(())
# }
```

`trailers`, `achievements`, `reddit`, `twitch` and `youtube` are returned as pages, as the API does, although the OpenAPI specification declares a single object. `suggested`, `twitch` and `youtube` are only available to business and enterprise API users: with a free key RAWG answers `401`, returned as `Error::Api { status: 401, .. }`.

Images are full URLs on `media.rawg.io`. `resized_image(url, width)` and `cropped_image(url, width, height)` rewrite them so RAWG serves a smaller version; other URLs are returned unchanged.

## Errors

Every call returns `Result<T, rawg_rs::Error>`:

```rust,no_run
# async fn example(client: rawg_rs::Client) {
use rawg_rs::Error;

match client.game(0).details().await {
    Ok(game) => println!("{}", game.name),
    Err(Error::Api { status: 404, .. }) => println!("not found"),
    Err(Error::RateLimited { retry_after }) => println!("retry in {retry_after:?}"),
    Err(Error::Timeout) => println!("too slow"),
    Err(error) => println!("{error}"),
}
# }
```

| Variant | When |
| --- | --- |
| `Error::Api { status, message }` | RAWG answered with an error status; `message` is its `detail` or `error` field, empty when the body is not JSON |
| `Error::RateLimited { retry_after }` | RAWG answered 429; `retry_after` comes from the `Retry-After` header |
| `Error::Timeout` | No answer within the timeout (30 seconds by default) |
| `Error::Network(source)` | Connection or TLS failure |
| `Error::Decode(source)` | The body is not the expected JSON, a required field (`id`, `name`...) is missing, or a date is malformed |

`Error` implements `std::error::Error` and is `#[non_exhaustive]`, so match it with a fallback arm.

## Development

```bash
cargo test                                 # integration tests and README examples
cargo cov                                  # tests + coverage, fails under 100% lines
cargo clippy --all-targets -- -D warnings
cargo fmt
```

Tests never call the real API: they run against a local [wiremock](https://crates.io/crates/wiremock) server. Each endpoint is tested with a response fixture written from the official OpenAPI specification (`tests/fixtures/`), and the typed result is serialized back to check that no field from the fixture was lost. `cargo cov` requires [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov).

## Attribution

Data and images come from [RAWG](https://rawg.io). Its terms of use require attributing RAWG as the source with an active hyperlink on every page that shows its data.
