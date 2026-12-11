# Skills for working on AltiCraft

Skills for contributors and their coding assistants: claiming work, writing and watching a pull request, and the rules for each area of the code. Each folder is one skill in the [Agent Skills](https://agentskills.io) format. `AGENTS.md` routes to them, and `scripts/check-skills.sh` checks that this table, the router and the folders agree.

Coding assistants that read project skills from `.agents/skills/` find them here. `.claude/skills` is a symlink to this folder. On Windows, enable symlinks (Developer Mode, then `git config core.symlinks true`) or point the tool at this folder.

| Skill | Loads when the agent |
|---|---|
| [`alticraft-contributing`](alticraft-contributing/SKILL.md) | helps someone choose and claim an issue and submit a contribution for review; the rules every PR follows |
| [`alticraft-file-pr`](alticraft-file-pr/SKILL.md) | opens or updates a pull request: the title, the body, the template sections, screenshots for visible changes |
| [`alticraft-babysit-pr`](alticraft-babysit-pr/SKILL.md) | has pushed a pull request: the local check, waiting for CI and review, reading results, fixing real findings |
| [`alticraft-full-stop`](alticraft-full-stop/SKILL.md) | is asked to take a change all the way to a pull request ready for review, with nobody watching; never merges |
| [`alticraft-takeover`](alticraft-takeover/SKILL.md) | finishes someone else's pull request or stalled claim and keeps their credit |
| [`alticraft-modernize`](alticraft-modernize/SKILL.md) | brings an old pull request up to date and decides whether to keep, rework or close it |
| [`alticraft-ground-rules`](alticraft-ground-rules/SKILL.md) | adds a dependency, asset, fixture, library file, format fact or wording: independence, licences, attribution, the product name |
| [`alticraft-crash-safety`](alticraft-crash-safety/SKILL.md) | writes non-test Rust, handles hostile input or investigates a crash |
| [`alticraft-file-formats`](alticraft-file-formats/SKILL.md) | changes what is read from or written to a design file, or touches import and export |
| [`alticraft-tests`](alticraft-tests/SKILL.md) | places or runs tests |
| [`alticraft-performance`](alticraft-performance/SKILL.md) | works on slow code, the window thread or drawing |

The area skills are adapted from [SolidCraft](https://github.com/tangency-labs/solidcraft)'s contributor skills (MIT OR Apache-2.0). `alticraft-file-pr`, `alticraft-babysit-pr`, `alticraft-full-stop`, `alticraft-takeover` and `alticraft-modernize` are adapted, through SolidCraft, from [tstack](https://github.com/t3dotgg/tstack) by Theo Browne, MIT licence ([LICENSE-tstack](LICENSE-tstack)).
