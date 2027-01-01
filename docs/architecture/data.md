# Data

The [orbit simulation example](../../simulation/examples/simulate_orbit.rs) keeps its model in memory for one run. The values below describe the current Rust variables. The example prints a summary and discards the state on exit.

## Scenario inputs

| Quantity | Representation | Meaning |
| --- | --- | --- |
| Earth's gravitational parameter | `gm: f64` | 3.986 × 10¹⁴ m³/s² |
| Earth radius | `earth_radius_m: f64` | 6,371,000 m, used to convert radius to altitude |
| Starting orbital radius | `radius_m: f64` | 6,771,000 m from Earth's center |
| Steps per predicted orbit | `steps: u32` | Positive count, default 4,000 |
| Step duration | `dt_s: f64` | Predicted period in seconds divided by the step count |

## State at a step

The origin is Earth's fixed center. The simulation uses a two-dimensional, non-rotating frame. Both vectors are pairs of `f64` values in x, y order.

- **Position** starts at `(radius_m, 0.0)` in meters on the positive x-axis.
- **Velocity** starts at `(0.0, circular_speed(gm, radius_m))` in m/s along the positive y-axis.
- **Elapsed time** after step $n$ is $n \Delta t$. The example discards the loop counter and carries only position and velocity into the next step.

## Measurements

The example keeps minimum and maximum radius and the largest absolute radius error in meters. It subtracts Earth's radius to report altitude in kilometers. At the end it measures the distance to the initial position. The [experiment table](../first-orbit/simulating-an-orbit.md) records these summaries for five step counts.

The [replay gap](proposals/target-architecture.md#g-04-portable-scenarios-and-replay) concerns which inputs and events to preserve. Storage technology is an open choice.
