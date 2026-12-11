---
name: alticraft-tests
description: "Use when writing, placing or running tests in AltiCraft: a regression test for a bug, a round-trip test for a file format, a test for a command, or when CI fails a test you did not touch."
---

# Where tests go and how to run them

## What earns a test
- A test guards a behaviour that a plausible change could break and no other test catches.
- Check behaviour and assert relations ("inside the board outline", "wider than the clearance", "unchanged after undo"). Do not test wiring, constants, a library's behaviour, exact values we chose or timings.
- A bug fix adds a test that fails without it, unless the fixed code is a few lines you can check by reading.

## Placement
- A regression test goes into its area's existing test file, never a new file named after the bug.
- Unit tests sit next to the code. Integration tests are one binary per crate, `tests/it/main.rs`.
- Every reader and writer has a round-trip test: read each fixture, write it, compare the bytes (`.agents/skills/alticraft-file-formats/SKILL.md`).
- Crash fixes add their input to the hostile-input tests of the code that crashed (`.agents/skills/alticraft-crash-safety/SKILL.md`).

## Expected values
- An expected value is one you can derive by hand, from geometry, or from a public standard. Say where it comes from in the test.
- Never take an expected value from a commercial product, and never change one to match AltiCraft's output.
- A check that needs an independent opinion runs an open-source tool as a separate program, as a black box. Nothing from it is linked or read.

## A failing test needs its fix
- A failing test cannot merge without its fix: it turns `main` red.
- Never delete, weaken, `#[ignore]` or skip a test to make a check pass. Cutting or quarantining a test is a PR of its own that lists every removed test and why.
- A failure that also happens on `main`'s latest run is not yours: say so, with the link to that run.

## Running
```sh
cargo test -p <crate>                 # the crate you changed
cargo test -p <crate> --test it <name>   # one integration test
cargo test --workspace                # what CI runs
```
- Tests run in their own processes: no shared state, no wall-clock timing, no network.
- Fixtures are small files in the repository with an ATTRIBUTION.md row. Large or third-party test files are fetched at pinned versions into the gitignored `corpus/`, never committed.
