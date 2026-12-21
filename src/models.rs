//! Lesson 1 — the domain model.
//!
//! Laravel equivalent: your Eloquent models + a PHP 8.1 enum.
//! Here there is no database and no magic: just plain data types.
//!
//! Replace every `todo!()` with real code. Run `cargo test` to check.

use crate::geo::{distance_km, Location};

/// What kind of vehicle this is.
/// (Provided for you: a "plain" enum, like a PHP 8.1 pure enum.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VehicleKind {
    Bike,
    EScooter,
}

/// The state a vehicle is in.
///
/// Unlike a PHP enum, a Rust enum variant can CARRY DATA.
/// `Reserved` remembers who reserved it, `Maintenance` remembers why.
#[derive(Debug, Clone, PartialEq)]
pub enum BikeStatus {
    Available,
    Reserved { user_id: u32 },
    InUse { user_id: u32 },
    Maintenance(String),
}

impl BikeStatus {
    /// A short human-readable label, e.g. for the CLI output.
    ///
    /// Expected values:
    /// - Available      -> "available"
    /// - Reserved { .. } -> "reserved"
    /// - InUse { .. }    -> "in use"
    /// - Maintenance(_)  -> "maintenance"
    ///
    /// TASK 2: implement with a `match`.
    pub fn label(&self) -> &'static str {

        match self {
            BikeStatus::Available => "available",
            BikeStatus::Reserved { .. } => "reserved",
            BikeStatus::InUse { .. } => "in use",
            BikeStatus::Maintenance(_) => "maintenance",
        }
    }
}

/// One rentable vehicle.
#[derive(Debug, Clone, PartialEq)]
pub struct Bike {
    pub id: u32,
    pub name: String,
    pub kind: VehicleKind,
    pub location: Location,
    pub status: BikeStatus,
    /// Battery percentage. `None` for normal bikes (they have no battery),
    /// `Some(0..=100)` for e-scooters.
    pub battery: Option<u8>,
}

impl Bike {
    /// Constructor for a normal (non-electric) bike.
    /// Provided as an example of an associated function (like a PHP `static` method).
    pub fn new_bike(id: u32, name: &str, location: Location) -> Self {
        Bike {
            id,
            name: name.to_string(),
            kind: VehicleKind::Bike,
            location,
            status: BikeStatus::Available,
            battery: None,
        }
    }

    /// Constructor for an e-scooter with the given battery level.
    ///
    /// TASK 3: build and return a `Bike` with kind `EScooter`,
    /// status `Available` and `battery: Some(battery)`.
    pub fn new_scooter(id: u32, name: &str, location: Location, battery: u8) -> Self {
        todo!("Task 3: like new_bike, but for a scooter")
    }

    /// Can a user rent this vehicle right now?
    ///
    /// Rules:
    /// - the status must be `Available`
    /// - a scooter needs MORE than 15% battery (`Some(16)` and up)
    /// - a bike has no battery (`None`), that's fine
    ///
    /// TASK 4: implement. Hint: `match` on `self.status` and `self.battery`,
    /// or look up `matches!`.
    pub fn is_rentable(&self) -> bool {
        todo!("Task 4: combine status and battery rules")
    }

    /// Distance from this vehicle to `point`, in kilometres.
    /// Provided: shows how a method borrows `self` and calls a free function.
    pub fn distance_to(&self, point: &Location) -> f64 {
        distance_km(&self.location, point)
    }
}

/// Find the closest vehicle that can be rented.
///
/// Returns `None` if the slice is empty or nothing is rentable.
/// Returns a REFERENCE (`&Bike`) into the slice: we don't copy the bike,
/// we just point at it. That's the ownership lesson of this task.
///
/// TASK 5: implement. Start with a `for` loop; afterwards, try rewriting
/// it with iterators (`.iter().filter(..).min_by(..)`).
pub fn find_nearest(bikes: &[Bike], from: Location) -> Option<&Bike> {
    todo!("Task 5: loop over bikes, keep the closest rentable one")
}
