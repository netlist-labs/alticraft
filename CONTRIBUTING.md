# Contributing to AltiCraft

Agents: start from the router in [AGENTS.md](AGENTS.md), which points to a short skill in
[`.agents/skills/`](.agents/skills/README.md) for each kind of work. This page is the human guide.

AltiCraft is open-source schematic capture and PCB layout written in pure Rust. Help is welcome,
whether that's a one-line fix or owning a whole area. This page covers the few rules that aren't
negotiable, how to send a change, and where help is needed.

The application source has not been published in this repository yet (see the
[roadmap](ROADMAP.md)). Until it is, contributions are to the documents, the rules and the
repository setup, and the build section below is short.

## Get it running

You need the Rust toolchain named in [rust-toolchain.toml](rust-toolchain.toml); `rustup` installs
it for you the first time you run `cargo` in the repository.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check            # needs cargo-deny: cargo install cargo-deny --locked
bash scripts/check-skills.sh
```

These are the checks CI runs. While the workspace has no crates, the `cargo` lines have nothing
to check and CI skips them.

## Rules that aren't negotiable

1. **Independent.** AltiCraft is written independently of every other design tool. Behaviour is
   designed from public documentation, general electronics design conventions and user feedback.
   We never copy another product's code, icons, artwork, help text, templates, component
   libraries or sample projects. The person or agent that operates a proprietary tool to describe
   its behaviour is never the one that writes the code. The full rules are in
   [docs/clean-room.md](docs/clean-room.md).
2. **No GPL, LGPL or AGPL code, not even reading it.** That rules out the source of KiCad,
   LibrePCB, Horizon EDA, gEDA, pcb-rnd, FreeRouting and Fritzing, including their importers for
   other tools' files and documents written from that source. AltiCraft is MIT OR Apache-2.0, and
   one borrowed function would put that at risk for everyone. Running an open-source application
   as a separate program to produce or check a file is fine; reading its source is not.
   Permissive dependencies are fine: note which one you're adding and why in the PR. The licence
   allowlist is in [deny.toml](deny.toml).
3. **Every asset is original or openly licensed and has a row in
   [ATTRIBUTION.md](ATTRIBUTION.md).** That covers icons, images, fonts, sample designs, symbols,
   footprints, 3D models and test files. A design file from a real product is private unless its
   owner released it.
4. **Never lose a design.** A file opened and saved without edits comes back byte for byte. Data
   AltiCraft does not understand is kept and written back unchanged. Files are written through a
   temporary file and one rename, so a crash leaves the old file or the new one.
5. **Never crash.** People trust a design tool with their work.
   - Non-test code never uses `unwrap`, `expect`, `panic!` or indexing on input-derived data, and
     there is no `unsafe`. The workspace lints deny them.
   - An unsupported case returns an error ("not supported yet: …"); it never panics.
   - Every crash fix comes with a regression test.
6. **Everything is a command, with a test.** A new feature is a command that the window, the
   command line and the automation interface all reach. Calling a command from a script never
   opens a dialog.
7. **Fast on modest hardware.** A change to drawing, picking or loading comes with a measurement
   from before and after.

[AGENTS.md](AGENTS.md) has the short form of these rules with what enforces each.

## Format knowledge

Some of the file formats AltiCraft reads have no public specification. What we know about them
comes from public documentation and from analysing files we generate or own, never from another
implementation's source. Each fact is written down in `docs/formats/` together with the files
that show it. If your change relies on a new fact about a format, add the fact and its evidence
in the same PR. See [docs/clean-room.md](docs/clean-room.md), section 3.

## Tests

- A test guards a behaviour that a plausible change could break. Don't test wiring, constants or
  a library's behaviour.
- A bug fix adds a test that fails without it, in the area's existing test file. Don't add a
  file named after the bug.
- A reader or writer has a round-trip test: read a file, write it, compare the bytes.
- Expected values are ones you can derive by hand or from a public standard. They never come from
  a commercial product, and they are never changed to match AltiCraft's own output.
- Never delete, weaken or `#[ignore]` a test to make a check pass.

## Sending a change

1. Work is tracked in [GitHub issues](https://github.com/netlist-labs/alticraft/issues). For
   anything bigger than a bug fix that has no issue yet, open one first. **Claim the issue with a
   draft PR** before you start, so two people don't build the same thing:
   - Check nobody has it: `gh pr list -R netlist-labs/alticraft --state open --search "#N"`.
   - Branch from the latest `main`, commit `git commit --allow-empty -m "claim: #N"`, push, and
     open a **draft** PR titled `<summary> (#N)`.
   - **The lowest-numbered open PR for an issue wins.** If yours lost, close it, or offer to help
     on the other one.
   - Push work in progress at least daily. A draft with no pushes for 72 hours may be taken over:
     comment on it first, then open your own claim.
   - Mark the PR ready for review when it is done.
2. Branch from `main` and keep the PR to one topic. Moving code and changing behaviour are
   separate PRs.
3. Run the checks above before pushing, and say in the PR what you ran and what you did not.
4. Reference the issue (`Fixes #12`).
5. Write the PR title and first sentence for someone who hasn't seen your chat, the issue or the
   code. Maintainers pick what to review from the title, and it becomes the commit on `main`. Say
   which part of the app changes and what a user now sees or can do.
   - Unclear: `fix(pcb): handle arc case in pour`
   - Clear: `Copper pour: a pour keeps its clearance around a track that ends in an arc`

   Use plain, literal English in PR text: one idea per sentence, active voice, and one word for
   one thing. This helps everyone, including readers whose first language isn't English.

**A PR has to explain itself.** Start the description with what it is, in plain words someone new
to the project would understand. If there's anything to look at, show it in the description: a
picture or short recording, captured yourself from a small example that can be public. Never
show a private design.

Contributors don't merge their own pull requests. A maintainer merges once the checks are green
and the review is done.

## Using AI coding agents

Agents are welcome, and they follow the same rules. Point yours at [AGENTS.md](AGENTS.md). You
are responsible for what it sends: read the diff before you open the PR, and make sure the agent
that wrote the code did not also operate a proprietary design tool or read GPL source during the
task (rules 1 and 2).

## Where help is wanted

See the [`help wanted`](https://github.com/netlist-labs/alticraft/labels/help%20wanted) and
[`good first issue`](https://github.com/netlist-labs/alticraft/labels/good%20first%20issue)
labels, and the order of work in [ROADMAP.md](ROADMAP.md).

Design files you own and can release as test fixtures are valuable: small schematics and boards
that each exercise one thing. Read [docs/clean-room.md](docs/clean-room.md), section 5, first.

## Security

Report a vulnerability privately, as [SECURITY.md](SECURITY.md) describes, never in a public
issue.

## Licence

By contributing you agree that your contribution is licensed as MIT OR Apache-2.0, like the rest
of AltiCraft. A contribution to the branding (`assets/branding`) is licensed under
[LICENSE-BRAND](LICENSE-BRAND), which lets the maintainers also license it as MIT OR Apache-2.0.
AltiCraft isn't affiliated with any vendor of electronics design software; product names are
trademarks of their owners (see [NOTICE](NOTICE)).
