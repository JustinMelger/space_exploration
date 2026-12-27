# First Orbit · Simulating an orbit

**Question.** How closely does the simulated spacecraft follow the 400 km circular orbit as we shorten the time step?

**Prediction.** Smaller steps should bring the spacecraft closer to its starting point after one predicted period. After the first two runs, we predicted a final gap of about 75 m at 4,000 steps. We also predicted a maximum radius error of about 1,330 m at 16,000 steps.

### How one step works

Use the [circular orbit model](circular-orbits.md) with Earth’s gravitational parameter $μ = 3.986 × 10^{14}$ m³/s². Start at $(6{,}771{,}000, 0)$ m with velocity $(0, 7{,}672.59)$ m/s. The program uses the full precision of the circular speed. Divide the predicted period $T$ of 5,544.86 seconds into $N$ equal steps of duration $\Delta t = T/N$.

The [step function](../../simulation/src/lib.rs) uses **semi-implicit Euler**. First calculate gravity at the current position. Then update velocity and use that new velocity to advance the position.

$$
\begin{aligned}
\mathbf{a}_n &= -\frac{\mu}{\lVert\mathbf{r}_n\rVert^3}\mathbf{r}_n \\
\mathbf{v}_{n+1} &= \mathbf{v}_n + \mathbf{a}_n \Delta t \\
\mathbf{r}_{n+1} &= \mathbf{r}_n + \mathbf{v}_{n+1} \Delta t
\end{aligned}
$$

Here $\mathbf{r}_n$ is the position vector at step $n$ and $\lVert\mathbf{r}_n\rVert$ is its length. The minus sign points gravity toward Earth's center.

### Two ways to measure error

- **Final gap** measures the distance from the starting point after one predicted period. We subtract the starting position from the final position, then measure the length of that difference.
- **Maximum radius error** measures the largest departure from the planned radius during the orbit. At each step we measure the distance from Earth's center, subtract the starting radius and take the absolute value. We keep the largest result.

Imagine a spacecraft halfway around a perfect circular orbit. It is two orbital radii from its starting point, yet its radius error is zero.

### Reproduce the results

Run [simulate_orbit.rs](../../simulation/examples/simulate_orbit.rs) from the repository root. The number after the double dash sets the step count. The default is 4,000.

```sh
cargo run --example simulate_orbit -- 4000
```

| Steps | Seconds per step | Final gap (m) | Maximum radius error (m) | Altitude range (km) |
| ---: | ---: | ---: | ---: | ---: |
| 1,000 | 5.5449 | 1,189.68 | 21,405.38 | 378.86–421.41 |
| 2,000 | 2.7724 | 297.42 | 10,669.28 | 389.40–410.67 |
| 4,000 | 1.3862 | 74.36 | 5,326.28 | 394.69–405.33 |
| 8,000 | 0.6931 | 18.59 | 2,661.05 | 397.34–402.66 |
| 16,000 | 0.3466 | 4.65 | 1,330.00 | 398.67–401.33 |

**Finding.** Each time we halved the time step, the maximum radius error roughly halved. The final gap shrank to about one-quarter. These ratios describe this circular orbit and these two measurements. At 4,000 steps we finished within 75 m of the start even though the altitude varied by over 10 km from lowest to highest.

The simulation runs for exactly one predicted period by construction. Measuring the simulated period independently will require timing a return crossing, for example when the spacecraft crosses the positive x-axis moving upward.

[← Circular orbits](circular-orbits.md) · [All experiments](../README.md) · [Next → Energy conservation](energy-conservation.md)
