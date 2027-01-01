# Space Exploration

Space Exploration is a personal learning project and a single-player game.
Each expedition turns a physics question into an experiment the player can run.

## Project references

- For architectural changes, compare the relevant [current views](docs/architecture/README.md)
  with the code and the [target](docs/architecture/proposals/target-architecture.md).
  Flag contradictions and trace proposals to a specific gap. Check approved
  scope and existing decisions before implementing. After verification, update
  affected views and gaps, record the implemented decision in an ADR and link
  the evidence. Keep unfinished work in the proposal.
- Consult the [Foundational Project Design](https://app.notion.com/p/43c41820be2b812ca1fbf0bf5ceda22d)
  when planning milestones, changing architecture or interpreting design goals.
  Distinguish agreed principles from proposals and open questions.
- Start with [the research index](docs/README.md) for physics, derivations,
  experiment status and measured results. Check the Rust source and tests for
  current behavior. If Notion is unavailable, use the local evidence and flag
  any design decision that needs confirmation.

## Working together

- During guided learning, take one concept at a time. Invite a prediction
  before running an experiment and give the learner room to write the Rust.
  When asked to implement or review a change, do that directly.
- Keep the physics in `simulation/` independent of the game engine. Document
  units, reference frames, assumptions and numerical methods. Validate changes
  against known solutions or convergence checks.
- Run `cargo test` and `cargo fmt --all --check` from the repository root
  after Rust changes. Reproduce affected experiments before reporting results.

## Repository skills

- `$update-docs` updates experiment notes and checks them against the code.
- `$orbit-quiz` asks one question at a time about theory, results or Rust.
- `$update-notion` saves requested updates to the existing Notion project.
  Keep quiz answers in chat until the learner asks to save them.
