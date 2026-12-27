---
name: update-docs
description: Update Space Exploration research notes under docs/ when asked to document physics, record an experiment, or reconcile theory and results with the Rust simulation.
---

# Update experiment notes

Start at `docs/README.md`. Follow the relevant expedition links and inspect the current Rust example, library functions and tests. Use the user's experiment or current changes to narrow a broad request. Keep edits in the repository docs unless the user asks for other changes.

## Write the note

- Update the relevant page in place. Give a new investigation its own page under `docs/<expedition>/` and connect it to the index and neighboring experiments.
- Begin with the question and any prediction the learner actually made. Explain the model, assumptions, derivation and units in plain language. Connect symbols to Rust variables. For a numerical method, name it and explain the update order.
- Record initial conditions, commands from the repository root, step size, duration, error definitions and tolerances where relevant. Distinguish proposed thresholds, analytical predictions and measured results. Keep planned work marked as planned until measurements exist.
- Preserve earlier observations and corrections. If a new run differs, check the inputs and method before explaining the discrepancy. End with the finding and the next open question.

## Verify the evidence

Run the relevant documented examples for the reported inputs when practical. For a time-step comparison, keep the physical duration fixed and check each reported row. Identify any results supplied by the user or left unverified.

In First Orbit, radius starts at Earth's center. The final gap uses the starting point. Maximum radius error compares each radius with the intended radius. Running for a prescribed period gives a position comparison. Measuring the period itself requires an independent event such as an axis crossing.

Check relative links, index status, units and rounding. Report what changed, what you reproduced and what remains open.
