# Architecture decision records

Write an ADR when an approved proposal has been implemented and verified. [P-001](../proposals/P-001-orbital-energy.md) is approved and awaiting implementation.

Give each implemented decision the next unused `ADR-NNN` identifier and a descriptive filename. Include:

- **Context.** Identify the gap, proposal ID, target revision and the constraint that mattered.
- **Decision.** State what shipped, why we chose it, the alternatives considered and any significant departure from the reviewed proposal.
- **Consequences.** Explain what became easier, what became harder and what remains open.
- **Evidence.** Link the relevant architecture views, experiment or tests and a lasting implementation reference such as a commit or pull request. Keep the proposal ID as text so the record survives retirement of the proposal file.

For partial delivery, record only the implemented choice. Keep the remaining work in the [proposal](../proposals/README.md). If a later choice replaces an earlier one, write a new ADR and mark the earlier record as superseded with a link to its successor.
