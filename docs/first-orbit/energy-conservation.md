# First Orbit · Energy conservation

**Planned experiment** · Ten orbits under gravity alone

Under [approved proposal P-001](../architecture/proposals/P-001-orbital-energy.md), the Rust library will calculate specific orbital energy at each step. The experiment will track the largest relative error and the step at which it occurs.

**Question.** How much does the spacecraft's energy per unit mass vary over ten predicted periods of coasting?

**Prediction.** In the ideal model, kinetic and gravitational potential energy can trade places while their sum stays constant. We expect smaller time steps to reduce the numerical error.

Compute the specific orbital energy in J/kg from the velocity components in m/s and the distance $r$ from Earth's center in meters.

$$
\varepsilon = \frac{v_x^2 + v_y^2}{2} - \frac{\mu}{r}
$$

**Proposed check.** Start with the [400 km circular orbit](circular-orbits.md). As in [the one-orbit simulation](simulating-an-orbit.md), $T$ is the predicted orbital period and $N$ is the number of steps per orbit. Run for $10N$ steps while keeping $\Delta t = T/N$. Record the largest relative energy error over the entire run and compare it with the proposed 0.1% target. Repeat with twice as many steps per orbit.

$$
\text{Relative energy error at step }n = \frac{|\varepsilon_n - \varepsilon_0|}{|\varepsilon_0|}
$$

[← Simulating an orbit](simulating-an-orbit.md) · [All experiments](../README.md)
