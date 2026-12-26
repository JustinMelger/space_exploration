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

#[cfg(test)]
mod tests {
    use super::{circular_period, circular_speed};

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
}
