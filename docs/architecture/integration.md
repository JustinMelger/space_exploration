# Integration

The two examples call the [simulation crate](../../simulation/src/lib.rs) directly in Rust. The [crate manifest](../../simulation/Cargo.toml) declares no external dependencies.

## One step across the library boundary

The [simulation example](../../simulation/examples/simulate_orbit.rs) calls the library once per step.

```rust
(position, velocity) = step(gm, position, velocity, dt_s);
```

The caller supplies the central body's gravitational parameter, the current position and velocity, and the step duration. The return value contains position first and velocity second. Both pairs use the same axes and [SI units](data.md) as the inputs. The caller must supply a position away from the origin, where point-mass gravity is undefined.

The command-line interface accepts one optional step count. The example prints human-readable results to standard output. The [future Godot adapter](proposals/target-architecture.md#g-03-interactive-flight) will need a contract for advancing time, sending commands and reading state.
