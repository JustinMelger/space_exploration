# Scientific validation

First Orbit models a spacecraft of negligible mass moving in a plane around a fixed, spherical Earth. Only Newtonian gravity acts on the spacecraft. The [model assumptions](../first-orbit/circular-orbits.md) define where the comparisons below apply.

| Claim | Evidence | Limit |
| --- | --- | --- |
| The circular speed and period match rounded reference values at 400 km. | [Rust tests](../../simulation/src/lib.rs) check speed within 1 m/s and period within 1 s. | Both checks use a single radius. |
| The integrator uses the updated velocity to advance position. | The unit test `step_uses_updated_velocity_to_advance_position` checks both vectors after half a second. | This establishes the update order for one step. |
| Shorter time steps reduce the maximum radius error in this benchmark. | The [five runs](../first-orbit/simulating-an-orbit.md) compare equal durations using 1,000 through 16,000 steps. | The observed error ratios depend on the orbit, method and measurement. |

## What remains unverified?

The simulation ends after one **predicted** period. A small final gap can coexist with a large altitude swing along the way. Measuring the period independently requires timing a return event, such as a crossing of the positive x-axis moving upward.

The [ten-orbit energy experiment](../first-orbit/energy-conservation.md) is planned. Its proposed tolerance and the independent period check are tracked in the [target architecture](proposals/target-architecture.md).

Run `cargo test` from the repository root to check the library and its documentation examples. The linked experiment notes contain the commands and numerical results for the orbit comparisons.
