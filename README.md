# Bike rental — learning Rust (and Laravel for Rust) step by step

A bike / e-scooter rental app, built **one lesson at a time** by a PHP/Laravel
developer learning Rust. The goal is not the app itself, it's understanding
every line of it.

Features we are heading towards: a map of nearby bikes, reserving a bike for
10 minutes, live GPS ride tracking, and per-minute billing.

## How lessons work

1. Each lesson lives in `lessons/NN-*.md`. It explains the Rust concept,
   compares it to what you already know from PHP/Laravel, and lists tasks.
2. The code has stubs marked `todo!("Task N: ...")`. Replace them with real code.
   `todo!()` compiles but panics at runtime, like `throw new \LogicException('TODO')`.
3. Tests in `tests/lessonNN.rs` describe the expected behaviour. Don't edit them:
   make them pass (`cargo test --test lesson01`).
4. Work on a branch `lesson-01`, commit as you go, push, and open a pull request
   into `main`. Claude reviews the PR: explains compiler errors, suggests more
   idiomatic Rust, and gives hints instead of answers.
5. After the PR is merged, the next lesson's stubs are added on `main`.

Stuck? Ask for a hint in the project thread. Paste the compiler error: Rust's
errors are long, but they are the best teacher you'll have.

## Roadmap

| # | Lesson | Rust concepts | Laravel equivalent |
|---|--------|---------------|--------------------|
| **Phase 1: plain Rust** ||||
| 1 | Model `Bike`, `Location`, `BikeStatus`; find the nearest bike in a CLI | structs, enums with data, `match`, `Option`, borrowing (`&`), `impl` | Eloquent model, PHP 8.1 enum, Artisan command |
| 2 | Load bikes from a JSON file | `serde`, `Result`, `?`, error enums, crates | `json_decode`, exceptions, Composer packages |
| **Phase 2: web API with Axum + SQLx** ||||
| 3 | `GET /bikes` HTTP endpoint | `async`/`await`, Tokio, Axum routing, extractors | routes + controllers, `JsonResource` |
| 4 | Postgres + migrations, "nearby bikes" query | SQLx, connection pool, compile-time checked SQL | migrations, Query Builder |
| 5 | Users and auth middleware | traits, middleware layers, password hashing | Sanctum, middleware |
| 6 | Reservations (10 min) with expiry job | transactions, `tokio::spawn`, shared state (`Arc`) | `DB::transaction`, queued jobs, scheduler |
| **Phase 3: rides** ||||
| 7 | Rides, live GPS over WebSocket, Leaflet map | WebSockets, channels, concurrency | Reverb / broadcasting, Echo |
| 8 | Per-minute pricing, ride history, fake payment | money types, traits for strategies, testing | services, Cashier-like flow |
| **Phase 4: Laravel for Rust** ||||
| 9 | Port the app to Laravel Rust (official, beta) | framework conventions in Rust | full circle |

## Running

```bash
cargo test                  # all tests
cargo test --test lesson01  # only lesson 1
cargo run -- 50.45 30.52    # the CLI (after lesson 1)
```

Install Rust with [rustup](https://rustup.rs). Recommended editor setup:
VS Code or RustRover with **rust-analyzer**, it shows types inline, which helps a lot.
