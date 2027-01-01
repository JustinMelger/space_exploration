# Security

First Orbit runs locally with the developer's permissions. The [orbit example](../../simulation/examples/simulate_orbit.rs) accepts a step count from the command line. The physical parameters come from the example's source. The program performs its calculations in memory and writes results to the terminal.

## Where validation happens

The example parses a single positive integer that fits in a Rust `u32`. It rejects zero, malformed values and extra arguments. A valid large count can still take a long time to run.

The [library](../../simulation/src/lib.rs) trusts the caller to supply physically meaningful inputs. For example, the gravity calculation divides by the distance to the origin. A position at the origin can produce non-finite results.

When we introduce [external scenarios](proposals/target-architecture.md#g-04-portable-scenarios-and-replay), revisit who checks units, finite values, valid radii and run length before a scenario starts.
