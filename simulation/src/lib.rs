//! Circular orbits and Newtonian gravity around a fixed central body.
//!
//! The body's center is at (0, 0). Positions and radii are in meters.
//! The parameter `gm` is the gravitational constant times the body's mass
//! in m³/s². The Earth examples use a radius of 6,371 km and an altitude of 400 km.

use std::f64::consts::PI;

/// Returns the speed in m/s needed to maintain a circular orbit.
///
/// The **circular orbit equation** follows from equating gravitational
/// and centripetal acceleration: `v = √(gm / radius_m)`.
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
/// Dividing the circumference by the [`circular_speed`] gives the circular
/// form of **Kepler's third law**: `T = 2π√(radius_m³ / gm)`.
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
/// The **Pythagorean theorem** gives `r = √(x_m² + y_m²)` from the two
/// signed offsets in meters from the center.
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
/// **Newton's law of universal gravitation** gives `g = gm / r²`, where
/// `r` is the [`distance_from_center`] in meters and `gm` is positive in m³/s².
/// The point-mass model is undefined at the origin.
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
/// To find the direction of gravity, **normalize the position vector**
/// by dividing each coordinate by the distance from the center. Multiplying
/// that unit vector by the negative of [`gravity_strength`] points the
/// acceleration toward the origin. Use a positive `gm` in m³/s² and a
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

/// Returns the updated velocity `(vx, vy)` in m/s after `dt_s` seconds.
///
/// **Semi-implicit Euler** updates velocity first. Use the acceleration
/// `(ax, ay)` in m/s² at the start of the step to update the initial
/// velocity `(vx, vy)` in m/s. Pass the result to [`update_position`].
///
/// # Examples
///
/// ```
/// use simulation::update_velocity;
///
/// let velocity = update_velocity(100.0, 0.0, -6.0, -8.0, 0.5);
/// assert_eq!(velocity, (97.0, -4.0));
/// ```
pub fn update_velocity(vx: f64, vy: f64, ax: f64, ay: f64, dt_s: f64) -> (f64, f64) {
    let new_vx = vx + ax * dt_s;
    let new_vy = vy + ay * dt_s;

    (new_vx, new_vy)
}

/// Returns the updated position `(x, y)` in meters after `dt_s` seconds.
///
/// **Semi-implicit Euler** uses the velocity at the end of the step to
/// advance the position. Pass the initial position `(x_m, y_m)` in meters
/// and the velocity `(next_vx, next_vy)` in m/s returned by [`update_velocity`].
///
/// # Examples
///
/// ```
/// use simulation::update_position;
///
/// let position = update_position(0.0, 0.0, 100.0, 0.0, 2.0);
/// assert_eq!(position, (200.0, 0.0));
/// ```
pub fn update_position(x_m: f64, y_m: f64, next_vx: f64, next_vy: f64, dt_s: f64) -> (f64, f64) {
    let new_x = x_m + next_vx * dt_s;
    let new_y = y_m + next_vy * dt_s;

    // Calculate and return the new (x, y) position in meters.
    (new_x, new_y)
}

/// Advances the spacecraft by `dt_s` seconds using **semi-implicit Euler**.
///
/// Pass the central body's gravitational parameter `gm` in m³/s², a position
/// in meters away from the origin, and a velocity in m/s. The result is
/// `(new_position, new_velocity)` in the same units.
///
/// The step evaluates [`gravity_acceleration`] at the starting position,
/// then calls [`update_velocity`] before advancing the position with
/// [`update_position`] using the new velocity.
///
/// # Examples
///
/// At 400 km above Earth on the positive x-axis, gravity pulls to the left.
///
/// ```
/// use simulation::step;
///
/// let gm = 3.986e14;
/// let position = (6_771_000.0, 0.0);
/// let velocity = (0.0, 7_673.0);
/// let dt_s = 10.0;
/// let (new_position, new_velocity) = step(gm, position, velocity, dt_s);
///
/// assert!((new_position.0 - 6_770_130.58).abs() < 0.01);
/// assert_eq!(new_position.1, 76_730.0);
/// assert!((new_velocity.0 + 86.94).abs() < 0.01);
/// assert_eq!(new_velocity.1, 7_673.0);
/// ```
pub fn step(
    gm: f64,
    position_m: (f64, f64),
    velocity_m_s: (f64, f64),
    dt_s: f64,
) -> ((f64, f64), (f64, f64)) {
    let (x_m, y_m) = position_m;
    let (vx, vy) = velocity_m_s;

    let (ax, ay) = gravity_acceleration(gm, x_m, y_m);
    let (next_vx, next_vy) = update_velocity(vx, vy, ax, ay, dt_s);
    let (new_x, new_y) = update_position(x_m, y_m, next_vx, next_vy, dt_s);

    ((new_x, new_y), (next_vx, next_vy))
}

#[cfg(test)]
mod tests {

    use super::{
        circular_period, circular_speed, distance_from_center, gravity_acceleration,
        gravity_strength, step, update_position, update_velocity,
    };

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

    #[test]
    fn update_velocity_applies_acceleration_over_two_seconds() {
        let (vx, vy) = update_velocity(100.0, 0.0, -10.0, -5.0, 2.0);
        assert_eq!((vx, vy), (80.0, -10.0));
    }

    #[test]
    fn update_position_moves_according_to_velocity_over_two_seconds() {
        let (x, y) = update_position(0.0, 0.0, 100.0, 50.0, 2.0);
        assert_eq!((x, y), (200.0, 100.0));
    }
    #[test]
    fn update_position_adds_displacement_to_initial_position() {
        let position = update_position(3_000_000.0, 4_000_000.0, 97.0, -4.0, 0.5);
        assert_eq!(position, (3_000_048.5, 3_999_998.0));
    }

    #[test]
    fn step_uses_updated_velocity_to_advance_position() {
        let (position, velocity) = step(2.5e14, (3_000_000.0, 4_000_000.0), (100.0, 0.0), 0.5);
        assert_eq!(velocity, (97.0, -4.0));
        assert_eq!(position, (3_000_048.5, 3_999_998.0));
    }
}
