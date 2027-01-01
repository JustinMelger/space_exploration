# Architecture proposals

A proposal takes one gap from the [target](target-architecture.md) and turns it into a change we can review and test.

| ID | Gap | Proposal | Status |
| --- | --- | --- | --- |
| P-001 | [G-01](target-architecture.md#g-01-scientific-measurements) | [Measuring orbital energy](P-001-orbital-energy.md) | Approved for implementation |

Use the next unused `P-NNN` identifier. Include the gap, target revision, current evidence, proposed change, alternatives, consequences, affected views and acceptance checks. A small proposal can cover one experiment.

Include a **Properties affected** section with a property, effect and check for each guarantee the change touches. Link existing properties to their owning views. Mark new ones **New** until implementation. If none are affected, say so. See [P-001](P-001-orbital-energy.md#properties-affected) for an example.

When the change ships, give each new property a permanent ID such as `P1` in its owning view. Record the guarantee, why it matters and the test location and name. If coverage is missing, explain why. Keep retired IDs reserved. Property IDs such as `P1` are distinct from proposal IDs such as `P-001`.

Record which scope the developer approves. If implementation changes an agreed constraint, bring that choice back for review. When a part ships, record it in an [ADR](../decisions/README.md) and update the views and target. Keep unfinished scope in the proposal with a link to the delivered part.

Once all parts have shipped and the record is complete, retire the proposal file. Replace active links with the ADR and keep the proposal ID and implementation reference in the ADR so the discussion remains traceable through Git.
