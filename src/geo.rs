//! Lesson 1 — geography helpers.

/// A point on Earth in decimal degrees.
///
/// `Copy` means this small struct is copied (like an int) instead of moved.
/// Try removing `Copy` later and see what the compiler says!
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Location {
    pub lat: f64,
    pub lon: f64,
}

impl Location {
    pub fn new(lat: f64, lon: f64) -> Self {
        Location { lat, lon }
    }
}

/// Mean Earth radius in kilometres.
pub const EARTH_RADIUS_KM: f64 = 6371.0;

/// Great-circle distance between two points, in km (haversine formula).
///
///   dlat = to_radians(b.lat - a.lat)
///   dlon = to_radians(b.lon - a.lon)
///   h    = sin²(dlat/2) + cos(a.lat_rad) * cos(b.lat_rad) * sin²(dlon/2)
///   d    = 2 * R * asin(sqrt(h))
///
/// TASK 1: implement it. `f64` has methods: `x.to_radians()`, `x.sin()`,
/// `x.cos()`, `x.asin()`, `x.sqrt()`, `x.powi(2)`.
pub fn distance_km(a: &Location, b: &Location) -> f64 {
    let dlat = (b.lat - a.lat).to_radians();
    let dlon = (b.lon - a.lon).to_radians();

    let h = dlat / 2.0;
    let h = h.sin().powi(2) + a.lat.to_radians().cos() * b.lat.to_radians().cos() * (dlon / 2.0).sin().powi(2);

    2.0 * EARTH_RADIUS_KM * h.sqrt().asin()
}
