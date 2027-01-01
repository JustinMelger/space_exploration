# Application

The [simulation library](../../simulation/src/lib.rs) supplies the physics. Each [example](../../simulation/examples/) chooses a scenario and controls how long it runs.

| Component | Responsibility |
| --- | --- |
| [Circular orbit example](../../simulation/examples/first_orbit.rs) | Compares the predicted periods at two radii using the library's circular orbit equations. |
| [Orbit simulation example](../../simulation/examples/simulate_orbit.rs) | Initializes the spacecraft, divides one predicted period into equal time steps, carries the state between calls and reports errors and altitude extrema. |
| Rust library | Calculates orbital speed, period, distances and Newtonian gravity. Advances a supplied state by one step using semi-implicit Euler. |

## Who owns the next step?

The simulation example calls `step` with its current position and velocity. Rust evaluates gravity at that position, updates velocity and uses the new velocity to advance position. The example replaces both pairs with the returned values and collects measurements.

The caller controls simulated time through the loop count and step duration. The library retains no state between calls. This matters when a second client needs to run the same orbit. See [the state ownership gap](proposals/target-architecture.md#g-02-simulation-state-and-time).
