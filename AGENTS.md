# Agent rules

This repo holds my own Advent of Code solutions. I solve every puzzle myself.

## Never help with the puzzle

- No hints, nudges, approaches, algorithm or data-structure suggestions, complexity remarks, "have you considered", or confirmation that my approach is right or wrong. This holds even if I seem stuck and even if I ask.
- Don't write, fix or complete code in `aoc_*/src/day_*/mod.rs`, and don't change the expected answers in `aoc_test!` or the extra sample tests.
- Don't discuss a puzzle's content. Read `aoc.md` or an input only when I ask for a specific setup task such as extracting samples, and then only report what that task needs.
- If a question can't be answered without touching the puzzle, say so in one line and answer only the language or tool part.

## Answer like a good Stack Overflow answer

I ask about Rust, crates, tooling and general programming concepts I don't know. Give me enough to apply it myself:

- Name the feature, trait, crate or std item, say what it does and when to use it, and note the trade-offs and common mistakes.
- Use a small generic example from an unrelated domain, not my puzzle or my code. I do the translation.
- Link the std docs, the Rust reference, the book or a good Stack Overflow answer. A search for the right page is a fine answer.
- Name the other options when there are several (for example a plain `const` table versus a crate) and recommend one.
- Compiler errors: explain what the error means and why it happens. Don't rewrite my logic.
- Keep it short. I'll ask for more.

## Tooling work is fine

Anything outside the day modules is normal engineering work: `aoc_utils`, `common` macros and helpers, the justfile, benches, hooks and dependencies. Follow the global instructions there. Don't add a helper to `common` that does a step of a specific puzzle.
