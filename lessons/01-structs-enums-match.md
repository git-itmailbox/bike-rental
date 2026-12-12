# Lesson 1: structs, enums, `match` and borrowing

**Goal:** model a bike fleet and find the nearest bike you can rent, from a CLI.

Files you'll touch: `src/geo.rs`, `src/models.rs`, `src/main.rs`.
Tests: `tests/lesson01.rs`.

---

## 1. Structs: a model without the magic

```rust
pub struct Bike {
    pub id: u32,
    pub name: String,
    pub location: Location,
    pub battery: Option<u8>,
    // ...
}
```

**Laravel:** this is your `Bike` Eloquent model, but with *declared, typed
fields* and no `$attributes` array behind it. No `__get`, no lazy loading, no
DB. If a field isn't in the struct, it doesn't exist; the compiler checks it.

Methods go in a separate `impl` block:

```rust
impl Bike {
    pub fn new_bike(id: u32, name: &str, location: Location) -> Self { ... } // "static" method
    pub fn distance_to(&self, point: &Location) -> f64 { ... }               // instance method
}
```

- No `self` parameter → associated function, called `Bike::new_bike(...)` (like `Bike::make()`).
- `&self` → reads the object (like `$this`, read-only).
- `&mut self` → may change the object.
- The last expression without `;` is the return value. `return` exists, but is rarely used at the end.

## 2. Enums that carry data

PHP 8.1:

```php
enum BikeStatus: string { case Available = 'available'; case Reserved = 'reserved'; }
```

Rust:

```rust
pub enum BikeStatus {
    Available,
    Reserved { user_id: u32 },
    InUse { user_id: u32 },
    Maintenance(String),
}
```

A Rust variant can hold its own data. `Reserved` knows *who* reserved the bike;
`Maintenance` knows *why*. In Laravel you'd need extra nullable columns
(`reserved_by`, `maintenance_reason`) and discipline to keep them consistent.
Here, a bike in `Available` state simply *cannot* have a `user_id`.

## 3. `match`: PHP's `match`, but exhaustive

```rust
match self {
    BikeStatus::Available => "available",
    BikeStatus::Reserved { .. } => "reserved",   // `..` = ignore the fields
    BikeStatus::Maintenance(reason) => ...,      // binds the String to `reason`
    // forget a variant and it won't compile
}
```

Like PHP's `match`, it's an expression that returns a value. Unlike PHP, the
compiler **refuses to build** if you forget a case. Add a new status in
lesson 6 and the compiler will list every place you need to update. That's the
superpower.

## 4. `Option` instead of `null`

Rust has no `null`. A value that may be missing is `Option<T>`:
`Some(80)` or `None`. Bikes have `battery: None`, scooters `Some(80)`.

```rust
match self.battery {
    None => ...,
    Some(level) if level > 15 => ...,   // a "match guard"
    Some(_) => ...,
}
```

**Laravel:** like `?int $battery`, except you *cannot* forget the null check:
you can't do arithmetic on an `Option<u8>` without unpacking it first.

`find_nearest` also returns `Option<&Bike>`: there may be no bike at all.
Think `Bike::query()->first()` returning `?Bike`.

## 5. Ownership and borrowing (the big new idea)

In PHP, objects are passed by handle and the garbage collector cleans up.
In Rust, **every value has exactly one owner**, and the value is freed when
the owner goes out of scope. Others can **borrow** it:

| Syntax | Meaning | Analogy |
|--------|---------|---------|
| `bike` | take ownership (moved, caller can't use it anymore) | handing over the original |
| `&bike` | shared borrow, read-only, many at once | lending a read-only copy of the key |
| `&mut bike` | exclusive borrow, can modify, only one at a time | lending the only key |

In this lesson:

- `find_nearest(bikes: &[Bike], from: Location) -> Option<&Bike>` borrows the
  fleet (`&[Bike]` is a "slice", a view into a `Vec`) and returns a reference
  **into** it. No copying. One test checks the returned reference points at the
  original bike.
- `Location` derives `Copy`, so it's copied like an `int` instead of moved.
  `Bike` contains a `String`, so it can't be `Copy`.
- `name: &str` vs `String`: `&str` is a borrowed piece of text, `String` an
  owned one. Constructors take `&str` and call `.to_string()` to own a copy.

Experiment: remove `Copy` from `Location`'s `#[derive(...)]`, run `cargo build`,
and read the error. Then put it back.

## 6. `#[derive(...)]`

`#[derive(Debug, Clone, PartialEq)]` asks the compiler to generate code:
`Debug` lets you print with `{:?}` (like `dd()`), `Clone` adds `.clone()`,
`PartialEq` makes `==` work. Similar to a trait in PHP, but generated for you.

---

## Tasks

Run `cargo test --test lesson01` after each task. Test names start with the task number.

1. **`geo::distance_km`**: haversine distance. The formula is in the doc comment.
2. **`BikeStatus::label`**: a `match` with one arm per variant.
3. **`Bike::new_scooter`**: like `new_bike`, with `EScooter` and a battery.
4. **`Bike::is_rentable`**: `Available` status, and scooters need > 15% battery.
5. **`models::find_nearest`**: closest rentable vehicle, or `None`.
   Write it with a `for` loop first. Once it passes, try a second version with
   iterators: `bikes.iter().filter(...).min_by(...)` (like a Laravel Collection
   chain). Hint: `f64` doesn't implement `Ord` (because of `NaN`); look at
   `f64::total_cmp`.
6. **`main.rs`**: read `lat lon` from the command line with `std::env::args()`.
   Then `cargo run -- 50.4547 30.5238` should print the fleet and the nearest bike.

**Bonus (optional):** make `main` print a friendly message instead of
panicking when the arguments aren't numbers (look at `match` on
`"abc".parse::<f64>()`; it returns a `Result`, which is lesson 2's topic).

## Done when

- `cargo test --test lesson01` shows 13 passed
- `cargo run` prints the fleet and "Nearest rentable: ..."
- `cargo clippy` has no warnings (try it, clippy is like PHPStan + PHP-CS-Fixer hints)

Then push your branch and open a PR. See the README for how reviews work.
