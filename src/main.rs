//! CLI entry point: `cargo run -- <lat> <lon>`
//!
//! Laravel equivalent: an Artisan command's `handle()` method.

use bike_rental::geo::Location;
use bike_rental::models::{find_nearest, Bike, BikeStatus};

fn main() {
    // A few vehicles around Kyiv city centre (hard-coded for now;
    // lesson 2 will load them from a JSON file).
    let mut fleet = vec![
        Bike::new_bike(1, "Green bike", Location::new(50.4501, 30.5234)),
        Bike::new_scooter(2, "Fast scooter", Location::new(50.4547, 30.5238), 80),
        Bike::new_scooter(3, "Tired scooter", Location::new(50.4505, 30.5240), 10),
        Bike::new_bike(4, "Red bike", Location::new(50.4410, 30.5200)),
    ];
    fleet[3].status = BikeStatus::Maintenance("flat tyre".to_string());

    // TASK 6: read latitude and longitude from the command line.
    // Hint: `std::env::args()` gives an iterator of `String`s
    // (like `$argv` in PHP). Use `.parse::<f64>()` and, for now,
    // `.expect("...")` to handle bad input.
    // If no arguments are given, use Location::new(50.4500, 30.5235).
    let me: Location = todo!("Task 6: parse args");

    for bike in &fleet {
        println!(
            "#{} {:<14} {:<12} {:.3} km",
            bike.id,
            bike.name,
            bike.status.label(),
            bike.distance_to(&me)
        );
    }

    match find_nearest(&fleet, me) {
        Some(bike) => println!("\nNearest rentable: {} ({:.0} m away)", bike.name, bike.distance_to(&me) * 1000.0),
        None => println!("\nNo rentable vehicles nearby"),
    }
}
