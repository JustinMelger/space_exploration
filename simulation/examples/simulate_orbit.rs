use simulation::{circular_period, circular_speed, distance_from_center, step};

fn main() -> Result<(), &'static str> {
    let mut args = std::env::args().skip(1);
    let steps = match args.next() {
        None => 4_000,
        Some(value) => value
            .parse::<u32>()
            .ok()
            .filter(|&count| count > 0)
            .ok_or("Steps must be a positive whole number, such as 8000")?,
    };
    if args.next().is_some() {
        return Err("Usage: cargo run --example simulate_orbit -- [steps]");
    }

    let gm = 3.986e14;
    let radius_m = 6_771_000.0;
    let period_s = circular_period(gm, radius_m);

    let mut position = (radius_m, 0.0);
    let mut velocity = (0.0, circular_speed(gm, radius_m));

    let dt_s = period_s / f64::from(steps);

    let mut max_error_m: f64 = 0.0;

    let earth_radius_m = 6_371_000.0;
    let mut min_radius_m = radius_m;
    let mut max_radius_m = radius_m;

    for _ in 0..steps {
        (position, velocity) = step(gm, position, velocity, dt_s);

        let radius_now_m = distance_from_center(position.0, position.1);
        min_radius_m = min_radius_m.min(radius_now_m);
        max_radius_m = max_radius_m.max(radius_now_m);

        let error_m = (radius_now_m - radius_m).abs();
        max_error_m = max_error_m.max(error_m);
    }

    println!("Steps: {steps}, time per step: {dt_s:.4} s");
    println!("Final position in meters: {position:?}");

    let error_m = distance_from_center(position.0 - radius_m, position.1);

    println!("Distance from starting point: {error_m:.2} m");
    println!("Maximum error: {max_error_m:.2} m");
    println!(
        "Lowest altitude: {:.2} km",
        (min_radius_m - earth_radius_m) / 1_000.0
    );
    println!(
        "Highest altitude: {:.2} km",
        (max_radius_m - earth_radius_m) / 1_000.0
    );

    Ok(())
}
