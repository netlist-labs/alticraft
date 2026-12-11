---
name: alticraft-ground-rules
description: "Use before adding any dependency, icon, image, font, sample design, symbol, footprint, 3D model, test file, fact about a file format or product wording to AltiCraft, or when unsure whether something may be copied, read or named. Covers independence from other design tools, GPL code, asset attribution and the product name."
---

# Independence, licences, assets and the name

The rules that cannot be broken in a PR. `AGENTS.md` lists them in one line each (rules 4 to 7 and 14); the long form is `docs/clean-room.md`.

## Independent
- Behaviour comes from public documentation, general electronics design conventions and user feedback.
- Never copy another product's code, icons, artwork, help text, tooltips, templates, rule sets, component libraries or sample projects.
- Two roles, never one session: the observer operates a proprietary tool and writes a behaviour specification; the implementer writes code from that specification and never operates the tool or reads its install. If your task is to write code, do not start, script or screenshot a proprietary design tool.
- Do not use remembered internals of a proprietary product (SDK class names, internal ids, persistence details). A fact with no public source or recorded evidence does not go in.
- Following another product's layout and key bindings is allowed. Every icon, colour and control is drawn or chosen by us.
- Command ids are our own: dotted, lower-case `<area>.<thing>[.<variant>]`, never another product's id.

## No GPL, LGPL or AGPL code
- Do not read, copy, port or link KiCad, LibrePCB, Horizon EDA, gEDA, Lepton EDA, pcb-rnd, FreeRouting or Fritzing: not their source, headers, patches, review pages, or documents that annotate the source. This includes their importers for other tools' files.
- Running such a tool as a separate program, as a black box, is fine: to make a fixture from our own input or to check that a file we wrote opens. Nothing from it is linked, bundled or shipped.
- Permissive dependencies are fine when their licence is on the allowlist in `deny.toml`: say which one you add and why in the PR. A licence that is not on the list needs a maintainer's yes on an issue first.
- Code adapted from other permissive projects keeps its notice and gets an ATTRIBUTION.md row with the source, commit and licence.
- This cannot be undone later. If you are unsure where something came from, leave it out and ask.

## Format facts
- A fact about a file format with no public specification comes from analysing files we generate or a contributor owns and released, and is written down in `docs/formats/` with the files that show it. `.agents/skills/alticraft-file-formats/SKILL.md` has the method.
- Never take one from a GPL implementation, the product's SDK, its install or its sample files.

## Assets, libraries and fixtures
- AltiCraft contains no iconography, images, fonts, templates, libraries or sample projects from commercial design products, ever. Screenshots of commercial software are never committed or attached to issues and PRs.
- Every asset and fixture is original or openly licensed from its original source, and has its ATTRIBUTION.md row in the same change.
- Symbol, footprint and 3D libraries keep their own licences: record the source, revision and licence, and do not embed them in the application by default. Draw a footprint from a data sheet's dimensions; do not paste the drawing.
- A real product's design files are private. A fixture is a file we generate, a file published for reuse, or a file its owner made and released with no third-party content and no personal data.

## The name
- AltiCraft everywhere: crates and binaries `alticraft-*`, environment variables `ALTICRAFT_*`, settings folders, docs, CI and packaging.
- The name, logo and app icon are under `LICENSE-BRAND`, not the code licence. A fork that is distributed gets its own name and logo.
- Feature names are ours, in ordinary words. Another product's name appears only in a factual compatibility statement ("opens `.PcbDoc` files"), in legal notices and in the names of the file formats we support.
