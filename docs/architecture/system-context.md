# System context

The developer runs First Orbit from a terminal to compare a prediction with a numerical trajectory. Both experiments run locally in a single process. The developer interprets the output and records findings in the [research notes](../README.md).

| Question | How to investigate it from the repository root |
| --- | --- |
| How does doubling the orbital radius change the period? | `cargo run --example first_orbit` compares two analytical predictions. |
| How closely does a simulated orbit follow the circle? | `cargo run --example simulate_orbit -- 4000` advances the spacecraft and prints a summary. |

The developer chooses the step count before launch. The spacecraft coasts for the entire run. The [target](proposals/target-architecture.md) introduces an astronaut who can maneuver the spacecraft and take measurements during flight.

See [application](application.md) for what runs inside the process.
