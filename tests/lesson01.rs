//! Lesson 1 tests. Don't edit these: make them pass!
//! Run only these with: `cargo test --test lesson01`

use bike_rental::geo::{distance_km, Location};
use bike_rental::models::{find_nearest, Bike, BikeStatus, VehicleKind};

fn kyiv() -> Location {
    Location::new(50.4501, 30.5234)
}

fn lviv() -> Location {
    Location::new(49.8397, 24.0297)
}

// ---------- Task 1: distance_km ----------

#[test]
fn task1_distance_to_same_point_is_zero() {
    assert!(distance_km(&kyiv(), &kyiv()).abs() < 1e-9);
}

#[test]
fn task1_distance_kyiv_lviv_is_about_469_km() {
    let d = distance_km(&kyiv(), &lviv());
    assert!((d - 469.0).abs() < 2.0, "got {d} km");
}

#[test]
fn task1_distance_is_symmetric() {
    let a = distance_km(&kyiv(), &lviv());
    let b = distance_km(&lviv(), &kyiv());
    assert!((a - b).abs() < 1e-9);
}

// ---------- Task 2: BikeStatus::label ----------

#[test]
fn task2_labels() {
    assert_eq!(BikeStatus::Available.label(), "available");
    assert_eq!(BikeStatus::Reserved { user_id: 7 }.label(), "reserved");
    assert_eq!(BikeStatus::InUse { user_id: 7 }.label(), "in use");
    assert_eq!(BikeStatus::Maintenance("brakes".into()).label(), "maintenance");
}

// ---------- Task 3: Bike::new_scooter ----------

#[test]
fn task3_new_scooter() {
    let s = Bike::new_scooter(9, "Zoom", kyiv(), 55);
    assert_eq!(s.id, 9);
    assert_eq!(s.name, "Zoom");
    assert_eq!(s.kind, VehicleKind::EScooter);
    assert_eq!(s.location, kyiv());
    assert_eq!(s.status, BikeStatus::Available);
    assert_eq!(s.battery, Some(55));
}

// ---------- Task 4: Bike::is_rentable ----------

#[test]
fn task4_available_bike_is_rentable() {
    assert!(Bike::new_bike(1, "b", kyiv()).is_rentable());
}

#[test]
fn task4_busy_statuses_are_not_rentable() {
    let mut b = Bike::new_bike(1, "b", kyiv());
    for status in [
        BikeStatus::Reserved { user_id: 1 },
        BikeStatus::InUse { user_id: 1 },
        BikeStatus::Maintenance("chain".into()),
    ] {
        b.status = status;
        assert!(!b.is_rentable(), "{:?} should not be rentable", b.status);
    }
}

#[test]
fn task4_scooter_battery_rule() {
    assert!(Bike::new_scooter(1, "s", kyiv(), 16).is_rentable());
    assert!(Bike::new_scooter(1, "s", kyiv(), 100).is_rentable());
    assert!(!Bike::new_scooter(1, "s", kyiv(), 15).is_rentable());
    assert!(!Bike::new_scooter(1, "s", kyiv(), 0).is_rentable());
}

// ---------- Task 5: find_nearest ----------

#[test]
fn task5_empty_fleet_returns_none() {
    assert_eq!(find_nearest(&[], kyiv()), None);
}

#[test]
fn task5_picks_the_closest() {
    let fleet = vec![
        Bike::new_bike(1, "far", lviv()),
        Bike::new_bike(2, "near", Location::new(50.4510, 30.5234)),
        Bike::new_bike(3, "medium", Location::new(50.4700, 30.5234)),
    ];
    assert_eq!(find_nearest(&fleet, kyiv()).map(|b| b.id), Some(2));
}

#[test]
fn task5_skips_vehicles_that_are_not_rentable() {
    let mut closest = Bike::new_bike(1, "closest but reserved", kyiv());
    closest.status = BikeStatus::Reserved { user_id: 42 };
    let fleet = vec![
        closest,
        Bike::new_scooter(2, "close but flat battery", Location::new(50.4502, 30.5234), 5),
        Bike::new_bike(3, "ok", Location::new(50.4600, 30.5234)),
    ];
    assert_eq!(find_nearest(&fleet, kyiv()).map(|b| b.id), Some(3));
}

#[test]
fn task5_nothing_rentable_returns_none() {
    let mut b = Bike::new_bike(1, "broken", kyiv());
    b.status = BikeStatus::Maintenance("gone".into());
    assert_eq!(find_nearest(&[b], kyiv()), None);
}

#[test]
fn task5_returns_a_reference_into_the_slice() {
    let fleet = vec![Bike::new_bike(1, "only", kyiv())];
    let found = find_nearest(&fleet, kyiv()).unwrap();
    // Same memory address: we borrowed, we did not clone.
    assert!(std::ptr::eq(found, &fleet[0]));
}
