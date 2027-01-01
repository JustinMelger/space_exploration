# Infrastructure

First Orbit runs locally from a terminal. The developer uses Cargo to build
and run one example at a time. Each run uses the CPU and finishes by printing
its results to standard output. The same Rust toolchain runs the tests headlessly.

## What Cargo builds

| Source | Role |
| --- | --- |
| [Workspace manifest](../../Cargo.toml) | Includes the `simulation` package. Run the commands below from the repository root. |
| [Package manifest](../../simulation/Cargo.toml) | Selects Rust edition 2024. The library uses the Rust standard library and declares no external dependencies. |
| [Library](../../simulation/src/lib.rs) | Supplies the physics and its unit and documentation tests. |
| [Examples](../../simulation/examples/) | Cargo builds each example as a separate executable linked to the library. |

## Reproduce a local run

```sh
cargo test --locked
cargo run --locked --example first_orbit
cargo run --locked --example simulate_orbit -- 4000
```

The last command requests 4,000 steps over one predicted orbit. The
[benchmark](../first-orbit/simulating-an-orbit.md) records the inputs and
expected output. The [data view](data.md) explains what survives the run.

## Known limitations

| Current limitation | Effect | Tracked in |
| --- | --- | --- |
| The workspace builds only the Rust simulation and its examples. | We can reproduce the orbit headlessly. We still need to measure how rendering affects performance on the development Mac. | [G-03 · Interactive flight](proposals/target-architecture.md#g-03-interactive-flight) |
