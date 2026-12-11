<!-- Title: which part of the app changes and what a user now sees or can do, clear to someone who hasn't seen your chat, the issue or the code. -->

## Change

Start with what this is, in plain words someone new to the project would understand: what it does and who it's for. Then describe the problem and the resulting behaviour. Link the issue when there is one (`Fixes #N`).

## Validation

What did you run, and what were the results? Name the checks that did not run. For a change to a file reader or writer, say which files round-trip byte for byte.

## Sources

<!-- Delete this section if the change adds none of these. -->

For a new dependency, asset, fixture, library file or fact about a file format: where it comes from, its licence, and its row in ATTRIBUTION.md or its note in docs/formats/. No source code of GPL, LGPL or AGPL tools was read for this change, and the session that wrote the code did not operate a proprietary design tool (docs/clean-room.md).

## Screenshots of the behaviour (when observable)

Put the picture or short recording here in the description. A file in the diff doesn't count: a maintainer has to be able to see what this is without opening the changed files.

For a visible change, show the actual result from a small example that can be public, before and after where there was a before. Coding agents run the app and capture the evidence themselves. Diagrams don't replace pictures. Never show a private design, a home folder, a user name or a token.
