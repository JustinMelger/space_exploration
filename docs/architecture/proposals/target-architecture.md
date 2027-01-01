# Target architecture

**Revision 1 · First Orbit** · Based on the [Foundational Project Design](https://app.notion.com/p/43c41820be2b812ca1fbf0bf5ceda22d).

The player should be able to maneuver a spacecraft, coast, measure an orbit and compare it with a prediction. A researcher should be able to repeat the same experiment from the command line.

**Agreed principles.** Keep the scientific model and its validation independent of the rendering engine. Make approximations explicit and test numerical behavior against known predictions.

**Working direction.** Rust owns physical state, simulation time, numerical methods, scientific measurements and portable mission rules. Godot is the initial client for controls, instruments and rendering. The briefing proposes a separate GDExtension adapter and an offline Python workspace for independent calculations. The binding, file formats and numerical tolerances remain open to evidence.

## Two ways to fly the same orbit

```mermaid
flowchart LR
    game[Godot cockpit] -->|Flight controls| adapter[Godot adapter]
    adapter -->|Timed commands| core[Rust simulation core]
    core -->|State and measurements| adapter
    adapter -->|Display data| game
    cli[Command-line experiment] -->|Scenario and timed commands| core
    core -->|State and measurements| cli
```

The adapter translates between Godot and simulation coordinates. The command-line experiment can replay the same maneuver by calling Rust directly.

## Gaps to close

Each gap below is open. Keep the IDs stable as the project evolves. A proposal can close part of a gap.

### G-01 Scientific measurements

The [library](../application.md) supplies gravity and circular orbit predictions. The [experiment](../scientific-validation.md) tracks radius error. We still need a reusable energy measurement and an independent period measurement.

**Check.** For the 400 km benchmark, time a return crossing and track the peak relative energy error over ten thrust-free periods. The briefing proposes period error below 1% and energy error below 0.1%. Record the step size and results even if a run misses a target.

[P-001](P-001-orbital-energy.md) is approved for the energy measurement. Implementation and verification are pending. Period measurement remains open.

### G-02 Simulation state and time

The [example](../application.md) owns the loop and carries the state. Move responsibility for advancing the authoritative state and clock into the engine-independent core so each client uses the same rules.

**Check.** Run the same initial conditions and timed commands with different display frame schedules. Compare position and velocity at matching simulated times using documented tolerances.

### G-03 Interactive flight

The [current interface](../integration.md) advances a coasting spacecraft. A player needs to control thrust, pause, accelerate time, inspect telemetry and reset the scenario.

**Check.** Fly the 400 km scenario in Godot, record a maneuver and reproduce it headlessly. Confirm that the adapter handles unit and coordinate conversions and that the Rust library still builds and tests independently.

### G-04 Portable scenarios and replay

The [data model](../data.md) lasts for one process. The design calls for portable, versioned scenarios, body data, mission definitions and saves. The choice of storage format depends on what must survive a restart.

**Check.** Save a scenario and the timing of a 5% reduction in tangential speed. Replay it in a fresh process with the same model and step size. Compare telemetry at matching times. Check that the [input boundary](../security.md) detects an unsupported version or invalid starting state before stepping.

When a relevant assumption changes, revise the target, identify what changed and review the affected [proposals](README.md) again.
