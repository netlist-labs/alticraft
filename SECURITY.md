# Security policy

AltiCraft reads complex design files and offers a command line and automation for scripts and
AI agents. Treat files, paths, command parameters and automation requests as potentially
malicious.

## Supported versions

AltiCraft is young and moves quickly, so only the latest release and `main` get security fixes.
Please check that the problem is still on `main` before reporting.

## Reporting a vulnerability

Please **don't open a public issue** for a security problem. Report it privately through GitHub:
open the repository's [Security tab](https://github.com/netlist-labs/alticraft/security) and
choose **Report a vulnerability**
([direct link](https://github.com/netlist-labs/alticraft/security/advisories/new)).

Please include:

- what you found and what an attacker gains;
- the steps you ran to reproduce it (a design file, a command or an automation request);
- the version or commit, the operating system and the architecture;
- crash logs or backtraces, with credentials, personal paths and private design content removed.

We acknowledge a report as soon as we can, keep you updated in the advisory, and credit you when
the fix is published unless you'd rather stay anonymous.

## Malicious test files

Don't attach a harmful or non-redistributable file to a public issue. In the advisory, give its
format, size, hash, what it does and how it was made (for example synthetic or fuzz-generated),
and we will agree how to send it. A file accepted into the repository as a regression test must
be minimised, free of personal and proprietary data, and legally redistributable.

## What counts as a security issue

Advisories are for problems where someone gets something they shouldn't, without already having
access to your computer or your account. For example:

- opening a project, schematic, board or library file from someone else runs code, or reads or
  overwrites files it shouldn't;
- a crafted file makes AltiCraft use unbounded memory or disk (a decompression bomb, an oversized
  count, deep nesting);
- import, export or project paths escape the folder they belong to;
- a website or another computer can reach or control AltiCraft;
- an agent gets past a prompt that promised to ask you first, or reaches files outside the
  folders it was given;
- a release package or an update can be tampered with;
- an API key or token gets sent somewhere it shouldn't go.

## What to report as a normal bug

Please [open an issue](https://github.com/netlist-labs/alticraft/issues/new) for these. They're
still worth fixing, but they aren't security issues:

- anything that needs a program already running on your computer as you;
- crashes or hangs, unless they also lead to something in the list above;
- a design that AltiCraft saves differently from the software it came from, with no security
  effect;
- anything that only happens in an unusual setup you'd have to choose on purpose.

## Before you send it

- **Run it.** Reproduce the problem on the latest release or `main`. If you only read the code,
  say so, and expect it to wait.
- **Check it yourself.** If a scanner or an AI agent found it, read the code and confirm it first.
  These tools tend to overrate what they find.
- **Say what's gained.** Name what the attacker needs and what they get. The maintainers set the
  final severity.

Reports that don't fit are closed with a short note, or moved to the issue tracker.
