---
name: alticraft-crash-safety
description: "Use when writing or reviewing non-test Rust in AltiCraft, handling design files, command parameters or automation input, or investigating a crash. A crash loses someone's work, so this outranks feature work."
---

# Never crash

People trust AltiCraft with their designs. This outranks feature work.

## In non-test code
- No `unwrap()`, `expect()`, `panic!`, `unreachable!`, `todo!` or `unimplemented!`. `[workspace.lints.clippy]` in `Cargo.toml` denies them and CI runs clippy with `-D warnings`; `clippy.toml` exempts tests. Every crate sets `[lints] workspace = true`.
- No `unsafe`: the workspace sets `unsafe_code = "forbid"`. If a platform call has no safe API, take a dependency that wraps it rather than an exception, and say why in the PR.
- Do not silence a lint with an `allow` attribute or a config edit. Fix the code it reports.
- Errors are `Result<T, E>` through the crate's error type and `?`. An unfinished feature returns an error ("not supported yet: ..."); it never panics.
- Input-derived numbers are hostile (design files, command parameters, automation requests): `get()` not `[i]`, checked arithmetic on sizes and offsets, finite checks on floats, caps on sizes, counts, recursion and loop counts.
- A failing command leaves the document as it was.
- Files are written through a temporary file and one rename (`.agents/skills/alticraft-file-formats/SKILL.md`).

## Proving a crash fix
- Every crash fix lands with a regression test that fails without the fix, in the area's existing test file (`.agents/skills/alticraft-tests/SKILL.md`).
- Add the crashing input to the hostile-input tests of the code that crashed, cut down to the smallest file or parameter set that still fails. Never commit the reporter's private design.

## When someone says the app crashed
- Ask for the version, the operating system, the steps and, if it can be public, a file cut down to the failing part.
- Reproduce it before you change code. A fix written from a guess often changes the path that works for everyone else.
- Crashes and data loss are taken before feature work.
