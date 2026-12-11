---
name: alticraft-file-pr
description: "Use when opening or updating an AltiCraft pull request: the title, the body, the template sections, and the screenshots a visible change needs."
---

# Filing a pull request

Adapted from tstack's file-pr (https://github.com/t3dotgg/tstack, MIT; see `.agents/skills/LICENSE-tstack`).

## Before you open it
- Look for an open PR on the same issue or files (`.agents/skills/alticraft-contributing/SKILL.md`). The lowest-numbered one wins.
- Read your diff against `origin/main`: one topic; no `plan/`, `target*/`, generated or media files; no private design. A docs-only PR touches no code file, not even a comment.

## The title
It becomes the commit on `main`. Form: `Area: what the user or caller now gets, in plain words`.
- Area: what people recognise (Schematic, Board, Routing, Copper pour, Libraries, Project files, Gerber export, CI, Docs), not a crate or file.
- Behaviour, not mechanism, in the present tense. For a fix, say what now works, not "fix bug".
- A refusal says what is refused and why, in a few words.
- No issue number (the merge adds `(#N)`), no `feat:`/`fix:`, no emoji, no "WIP" (open a draft). Under about 100 characters, important words first.

Examples:
- Good: `Copper pour: a pour keeps its clearance around a track that ends in an arc`
- Good: `Project files: a project with a missing sheet opens and lists the sheet as missing`
- Bad: `fix(pcb): handle arc case in pour`. Better: the first line above.
- Bad: `Quick menu for the selection`. Better: `Selection: a quick menu of what you can do with the selection`

## The body
Open with the problem as a user meets it, then the result. Don't list the functions you changed. Write in your own words: no chat transcripts, chat links or tool footers. Fill in `.github/pull_request_template.md`:
- `Fixes #N` when there is an issue.
- Validation: what you ran and what came out, and which checks did not run. For a reader or writer, which files round-trip byte for byte.
- Sources: for a new dependency, asset, fixture, library file or format fact, where it comes from and where it is recorded (`.agents/skills/alticraft-ground-rules/SKILL.md`). Delete the section when there is none.

## Pictures
- Screenshots or a short recording in the description, captured yourself from a small public example. A file in the diff doesn't count.
- The whole flow, uncropped: the command, each dialog, the picks, the result; before and after is best.
- Diagrams don't replace pictures. Check pictures and logs for private designs, home folders, user names and tokens. Never show another product's window.

## Links and opening
Name every PR and issue with a few words and its full link. Open it ready for review once the change is done (a claim is the one draft case), then follow `.agents/skills/alticraft-babysit-pr/SKILL.md`.
