use std::f64::consts::PI;


fn main() {

    // speed for a circular orbit 400 km above earth.
    // earth radius = 6,371 km
    // gravitational parameter GM = 3,986 x 10^14 m^3/s^2
    // circular speed v = sqrt(GM / r)

    let radius_m: f64 = (400.0 + 6_371.0) * 1_000.0;
    let gm: f64 = 3.986e14;
    let speed_m_s = (gm / radius_m).sqrt();


    // circumference = 2 * pi * r
    let circumference_m = 2.0 * PI * radius_m;
    let time_s = circumference_m / speed_m_s;


    println!("{}", time_s);
}
