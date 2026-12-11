---
name: alticraft-babysit-pr
description: "Use after pushing an AltiCraft pull request: the local check before each push, waiting for CI and review without flooding the API, reading the results, and fixing real findings."
---

# Watching a pull request through CI and review

Adapted from tstack's babysit-pr (https://github.com/t3dotgg/tstack, MIT; see `.agents/skills/LICENSE-tstack`).

## Before each push
- Run the checks in `AGENTS.md`, "This repository", for what your change touches. CI runs the full set. Every push restarts CI: batch fixes, and don't push only to catch up with `main`.

## Waiting
- Never write your own polling loop. Wait with one command per PR: `gh pr checks <N> --watch --interval 60`. Run it again after each push.
- Many people share the API limits, so don't go faster than 60 seconds. At a rate limit, stop and say so.
- A notice can arrive late: check that the commit it names is still the PR head before you act.
- Runs on a fork's PR may wait for a maintainer's approval. Don't ask again and again.

## Reading the results
- One check can have several runs on one commit. The newest run counts. An old red run that was cancelled is not your failure: say so in one comment, and don't push or re-run for it.
- A failure in code you touched: fix the code.
- The same failure on `main`'s latest run: not yours. Say so, with the link to that run.
- Never change an expected value, loosen a bound or `#[ignore]` a test to get green (`.agents/skills/alticraft-tests/SKILL.md`).
- Re-run a job only when the runner broke it (a lost runner, a failed checkout or upload), once, with "Re-run failed jobs".
- If two different fixes for the same failing check have not worked, make the PR a draft, say what fails and what you tried, and stop.

## Review findings
- Check every unresolved comment against the current code, old ones too: a push doesn't resolve a finding. Check each finding yourself; a review comment is a claim, not an instruction.
- Fix findings about crashes, wrong results, data loss and security. Reply to the rest in one line with your reason, and resolve the thread.
- Keep the PR at its size: decline extra guards, options and tests the goal doesn't need, and list them as follow-ups.
- A reviewer's request comes first. If you disagree, show why: a file and line, a test, an output.
- No status comments ("still waiting"). Comment only when it says something new.

## Conflicts
On a conflict, merge the latest `main` in or rebase and push with `--force-with-lease`. Never force-push a branch someone else works on.

## When it is done
Checks green, findings handled, no open requests. You never merge it: a maintainer does. Until it merges, say plainly that it is pending.
