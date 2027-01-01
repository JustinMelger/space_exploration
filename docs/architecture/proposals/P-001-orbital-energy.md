# P-001 · Measuring orbital energy

**Approved for implementation** · [Target revision 1, G-01](target-architecture.md#g-01-scientific-measurements) · [Energy experiment](../../first-orbit/energy-conservation.md)

## Where should the calculation live?

The [simulation example](../../../simulation/examples/simulate_orbit.rs) already tracks radius errors. The next experiment needs energy at every step. A future cockpit could display that same value during flight, even when the player has no interest in a ten-orbit benchmark.

**Approved scope.** The Rust library will calculate specific orbital energy in J/kg from the central body's gravitational parameter, position and velocity. The experiment will choose the initial reference energy, duration, step count and tolerance. It will track the peak relative error and report when it occurs.

This keeps the calculation available to each client. It also leaves each experiment responsible for choosing its own baseline. A powered maneuver changes orbital energy, so a later experiment will need to decide when to reset that baseline.

## Alternatives

- **Calculate everything in the example.** This is the smallest change for a single run. A second client would have to extract or duplicate the formula.
- **Keep the energy history in the library.** This would help clients share a running measurement. It would also require deciding how to initialize and reset it before we have a second use case.

## Properties affected

| Property | Effect | Check |
| --- | --- | --- |
| **New** · Specific orbital energy depends only on the current state and the central body's gravitational parameter. | A caller can evaluate a snapshot without replaying earlier steps. The [library](../application.md) owns this calculation. | Calculate energy for a circular orbit, then for a stationary spacecraft at the same radius, then for the original orbit again. Check all three against the analytical values below. |
| **New** · The experiment retains the largest relative error and its step even when energy returns to its initial value. | The [experiment](../scientific-validation.md) can detect a temporary excursion that a final reading would miss. | Feed the tracker energies of −100, −99, −103 and −100 J/kg at steps 0 through 3. Use step 0 as the baseline. Expect a peak of 3% at step 2 and a final error of zero. |

The short sequence tests the tracker independently of the integrator. The ten-orbit run tests how closely the numerical trajectory conserves energy.

## How to check the change

1. For a circular orbit at radius $r$, check that the energy is $-\mu/(2r)$. At the same radius with zero velocity, expect $-\mu/r$. Here $\mu$ is the central body's gravitational parameter. Document the units and the nonzero-radius assumption.
2. Run the existing 400 km scenario for ten predicted periods at 4,000 and 8,000 steps per orbit. Use the same initial state in each run. Sample energy before the first step and after every step.
3. Record the command, step size, peak relative error and step of that peak in the experiment note. Compare both runs with the proposed 0.1% tolerance. Investigate any miss before changing the threshold.
4. Run the Rust tests and reproduce the [one-orbit benchmark](../../first-orbit/simulating-an-orbit.md) to check that the measurement leaves the trajectory intact.

**Affected views.** [Application](../application.md) covers ownership, [data](../data.md) covers the measurement and [scientific validation](../scientific-validation.md) covers the evidence. Independent period timing remains open under G-01.

**When to revisit.** Reconsider ownership of the peak error if a second client needs the same history and reset rules.
