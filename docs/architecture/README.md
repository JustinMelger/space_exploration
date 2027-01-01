# Space Exploration architecture

First Orbit currently runs as two command-line examples backed by one Rust library. The [target architecture](proposals/target-architecture.md) describes the game we want to build and the gaps we can work on next.

## Current views

| View | Question |
| --- | --- |
| [System context](system-context.md) | Who runs an experiment and what do they observe? |
| [Application](application.md) | Who advances the spacecraft and who owns the simulation loop? |
| [Integration](integration.md) | What crosses the boundary between the example and the library? |
| [Data](data.md) | What describes a scenario, a moment in flight and a measurement? |
| [Infrastructure](infrastructure.md) | How do we build, test and run the simulation locally? |
| [Security](security.md) | Which inputs cross a trust boundary and what gets checked? |
| [Scientific validation](scientific-validation.md) | What do our tests and experiments establish? |

## How we reconcile the design

1. **Check a claim.** Compare the relevant view with code, tests or a reproducible run. If they disagree, investigate whether the description is stale or the behavior is unintended.
2. **Identify a gap.** Compare the verified view with the target. Give the gap a stable ID and describe what would demonstrate that we closed it.
3. **Review a [proposal](proposals/README.md).** Pick one gap, describe the tradeoffs and agree on the scope and checks before implementation.
4. **Record what shipped.** Update the affected views and the gap in the same change as the implementation. Write an [architecture decision record (ADR)](decisions/README.md) explaining the choice and its consequences. Keep the measurements in the [research notes](../README.md).
