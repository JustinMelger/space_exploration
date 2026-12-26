use simulation::circular_period;


fn main() {

    // speed for a circular orbit 400 km above earth.
    // earth radius = 6,371 km
    // gravitational parameter GM = 3,986 x 10^14 m^3/s^2
    // circular speed v = sqrt(GM / r)

    let radius_m: f64 = (400.0 + 6_371.0) * 1_000.0;
    let gm: f64 = 3.986e14;

    // circumference = 2 * pi * r
    let time_s = circular_period(gm, radius_m);

    let outer_radius_m = 2.0 * radius_m;
    let outer_time_s = circular_period(gm, outer_radius_m);
    let period_ratio = outer_time_s / time_s;

    println!("Inner orbit: {:.1} minutes", time_s / 60.0);
    println!("Outer orbit: {:.1} minutes", outer_time_s / 60.0);
    println!("The outer orbit takes {period_ratio:.2} times as long.");
}
