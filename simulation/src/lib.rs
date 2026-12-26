//! Circular orbits and Newtonian gravity around a fixed central body.
//!
//! The body's center is at (0, 0). Positions and radii are in meters.
//! The parameter `gm` is the gravitational constant times the body's mass
//! in m³/s². The Earth examples use a radius of 6,371 km and an altitude of 400 km.

use std::f64::consts::PI;

/// Returns the speed in m/s needed to maintain a circular orbit.
///
/// Pass a positive `gm` in m³/s² and a positive `radius_m` measured from
/// the body's center. The velocity must be perpendicular to the radius.
///
/// # Examples
///
/// ```
/// use simulation::circular_speed;
///
/// let radius_m = (6_371.0 + 400.0) * 1_000.0;
/// let speed_m_s = circular_speed(3.986e14, radius_m);
/// assert!((speed_m_s - 7_673.0).abs() < 1.0);
/// ```
pub fn circular_speed(gm: f64, radius_m: f64) -> f64 {
    (gm / radius_m).sqrt()
}

/// Returns the time in seconds to complete one circular orbit.
///
/// The period is the circumference divided by the [`circular_speed`].
/// Both functions take the same positive `gm` in m³/s² and orbital radius
/// in meters from the body's center.
///
/// # Examples
///
/// ```
/// use simulation::circular_period;
///
/// let period_s = circular_period(3.986e14, 6_771_000.0);
/// assert!((period_s - 5_545.0).abs() < 1.0);
/// ```
pub fn circular_period(gm: f64, radius_m: f64) -> f64 {
    let circumference_m = 2.0 * PI * radius_m;
    let speed_m_s = circular_speed(gm, radius_m);
    circumference_m / speed_m_s
}

/// Returns the distance in meters from the body's center to `(x_m, y_m)`.
///
/// Both coordinates are signed offsets in meters from the center.
///
/// # Examples
///
/// ```
/// use simulation::distance_from_center;
///
/// assert_eq!(distance_from_center(-3.0, 4.0), 5.0);
/// ```
pub fn distance_from_center(x_m: f64, y_m: f64) -> f64 {
    (x_m.powi(2) + y_m.powi(2)).sqrt()
}

/// Returns the magnitude of gravitational acceleration in m/s².
///
/// For a positive `gm` in m³/s², gravity weakens with the square of the
/// distance from the center. The position `(x_m, y_m)` must be in meters
/// and away from the origin, where the point-mass model is undefined.
///
/// # Examples
///
/// ```
/// use simulation::gravity_strength;
///
/// let g = gravity_strength(3.986e14, 0.0, 6_771_000.0);
/// assert!((g - 8.69).abs() < 0.01);
/// ```
pub fn gravity_strength(gm: f64, x_m: f64, y_m: f64) -> f64 {
    let radius_m = distance_from_center(x_m, y_m);
    gm / radius_m.powi(2)
}

/// Returns the components `(ax, ay)` of gravitational acceleration in m/s².
///
/// The acceleration points from `(x_m, y_m)` toward the origin and has
/// magnitude [`gravity_strength`]. Use a positive `gm` in m³/s² and a
/// position in meters away from the origin.
///
/// # Examples
///
/// Directly above the center, gravity points along the negative y-axis.
///
/// ```
/// use simulation::gravity_acceleration;
///
/// let (ax, ay) = gravity_acceleration(3.986e14, 0.0, 6_771_000.0);
/// assert_eq!(ax, 0.0);
/// assert!((ay + 8.69).abs() < 0.01);
/// ```
pub fn gravity_acceleration(gm: f64, x_m: f64, y_m: f64) -> (f64, f64) {
    let radius_m = distance_from_center(x_m, y_m);
    let g = gravity_strength(gm, x_m, y_m);

    let ax = -g * (x_m / radius_m);
    let ay = -g * (y_m / radius_m);

    (ax, ay)
}

#[cfg(test)]
mod tests {

use super::{circular_period, circular_speed, distance_from_center, gravity_strength, gravity_acceleration};

    #[test]
    fn circular_speed_at_400_km() {
        let speed_m_s = circular_speed(3.986e14, 6_771_000.0);
        let error_m_s = (speed_m_s - 7_673.0).abs();

        assert!(error_m_s < 1.0, "Got {speed_m_s} m/s");
    }

    #[test]
    fn circular_period_at_400_km() {
        let time_s = circular_period(3.986e14, 6_771_000.0);
        let error_s = (time_s - 5_545.0).abs();

        assert!(error_s < 1.0, "Got {time_s} s");
    }

    #[test]
    fn distance_from_center_for_3_4_5_triangle() {
        let distance_m = distance_from_center(3.0, 4.0);
        assert_eq!(distance_m, 5.0);
    }

    #[test]
    fn gravity_strength_at_400_km() {
        let g_m_s2 = gravity_strength(3.986e14, 0.0, 6_771_000.0);
        let error_m_s2 = (g_m_s2 - 8.69).abs();

        assert!(error_m_s2 < 0.01, "Got {g_m_s2} m/s^2");
    }

    #[test]
    fn gravity_acceleration_2_5() {
        let (ax, ay) = gravity_acceleration(2.5e14, 3_000_000.0, 4_000_000.0);
        assert_eq!(ax, -6.0);
        assert_eq!(ay, -8.0);
    }
}
