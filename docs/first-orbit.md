# First Orbit · Circular orbits

**If we double the orbital radius, how much longer does one orbit take?**

Our prediction was more than twice as long. The spacecraft has twice as far to travel, and we expect it to move more slowly in the larger circular orbit.

## What we’re modeling

Imagine switching off the engines 400 km above Earth. The spacecraft is moving sideways, tangent to a circle around Earth. Gravity pulls it inward, continuously changing its direction. At the right speed, the spacecraft stays at the same altitude as it falls around Earth.

We treat Earth as a fixed, spherical body and the spacecraft as a particle with negligible mass compared with Earth. Only Earth's gravity acts on the spacecraft. We ignore atmospheric drag, thrust and other celestial bodies. These equations give us a reference solution for an exactly circular orbit.

| Quantity | Symbol | Rust name | Unit |
| --- | --- | --- | --- |
| Earth's gravitational parameter | $\mu = GM$ | `gm` | m³/s² |
| Distance from Earth's center | $r$ | `radius_m` | m |
| Circular speed | $v$ | `speed_m_s` | m/s |
| Period, or time for one revolution | $T$ | `time_s` | s |

Here $G$ is the gravitational constant and $M$ is Earth's mass. We use their product $\mu = 3.986 \times 10^{14}\ \mathrm{m^3/s^2}$.

Altitude is measured from the surface. To get the orbital radius, add Earth's radius and convert kilometers to meters.

$$
r = (6{,}371 + 400) \times 1{,}000 = 6{,}771{,}000\ \mathrm{m}
$$

## How fast must the spacecraft travel?

Newton's law of gravitation gives the inward acceleration $\mu/r^2$. Traveling in a circle at constant speed requires an inward acceleration of $v^2/r$. Gravity supplies that acceleration, so we can set the two expressions equal.

$$
\frac{\mu}{r^2} = \frac{v^2}{r}
$$

Multiply both sides by $r$ and take the positive square root to get the speed.

$$
v = \sqrt{\frac{\mu}{r}}
$$

This is the formula in [circular_speed](../simulation/src/lib.rs). Dividing m³/s² by meters gives m²/s². Taking the square root gives m/s. At 400 km altitude, the result is **7,672.59 m/s**.

## How long does one orbit take?

In a circular orbit the speed stays constant, so [circular_period](../simulation/src/lib.rs) divides the circumference by the speed.

$$
T = \frac{2\pi r}{v} = \frac{2\pi r}{\sqrt{\mu/r}} = 2\pi\sqrt{\frac{r^3}{\mu}}
$$

Squaring both sides gives **Kepler's third law** for circular orbits.

$$
T^2 = \frac{4\pi^2}{\mu}r^3
$$

For two orbits around Earth, the factor $4\pi^2/\mu$ is the same. Divide the two equations and take the square root to predict the ratio of the periods.

$$
\frac{T_2}{T_1} = \left(\frac{r_2}{r_1}\right)^{3/2} = 2^{3/2} = 2\sqrt{2} \approx 2.83
$$

Doubling the radius doubles the circumference. It also reduces the circular speed by a factor of $\sqrt{2}$. Both effects increase the travel time.

## Try the experiment

Run [first_orbit.rs](../simulation/examples/first_orbit.rs) from the repository root.

```sh
cargo run --example first_orbit
```

| Orbit | Radius from Earth's center | Altitude above Earth | Period |
| --- | ---: | ---: | ---: |
| Inner | 6,771 km | 400 km | 92.4 min |
| Outer | 13,542 km | 7,171 km | 261.4 min |

The example reports a period ratio of **2.83**, matching the prediction. It doubles the radius from Earth's center. Doubling the altitude to 800 km would give a radius of only 7,171 km.

## What the tests check

Run `cargo test` from the repository root. The two [unit tests](../simulation/src/lib.rs) check the inner orbit against rounded reference values of 7,673 m/s and 5,545 s. They allow absolute errors below 1 m/s and 1 s respectively.

These calculations give us a benchmark for a future simulation. Once we advance the spacecraft's position and velocity in small time steps, we can measure how long it takes to return to its starting point and compare that measurement with the predicted 5,544.86 seconds.
