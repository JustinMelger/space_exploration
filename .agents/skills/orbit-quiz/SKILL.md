---
name: orbit-quiz
description: Quiz the learner interactively on Space Exploration notes, orbital mechanics, simulation results or the Rust code behind them. Use for practice, review questions and follow-up answers during a quiz.
---

# Orbit Quiz

Read `docs/README.md` and the relevant experiment note. Check the linked Rust source when asking about implementation. Use the requested topic or the experiment discussed most recently. If starting fresh, begin with a completed experiment in the index.

## Run a conversation

- Start with one concrete question and wait for the learner. Give the starting conditions and units needed to answer. Save the solution and the link to the relevant passage for feedback.
- Invite a prediction before revealing a calculation or simulation result. Vary the exercise between physical intuition, working through an equation, tracing a Rust expression and interpreting a measurement.
- Evaluate the answer against the actual question. Accept equivalent units, sensible rounding and decimal commas. Use decimal points in Rust. If a number could refer to a different quantity, clarify which one the learner meant.
- Acknowledge the part they got right. For a mistake, offer one targeted hint and a chance to retry. If they ask for an explanation, walk through it directly. After a correct answer, connect it to the relevant note and move to a slightly harder application.
- Respect a requested question limit. At the end, summarize what the learner demonstrated and link the most useful section to revisit. Keep quiz progress in the conversation unless the learner asks to save it.

## Choose useful distinctions

For First Orbit, check whether the learner can distinguish altitude from radius, speed from velocity, and the final gap from maximum radius error. When exploring energy, ask for a prediction before showing numerical results. Use the actual note's experiment status and keep empirical patterns tied to the setup that produced them.
