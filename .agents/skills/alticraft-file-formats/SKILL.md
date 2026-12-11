---
name: alticraft-file-formats
description: "Use when an AltiCraft change reads or writes a design file (project, schematic, board, library), adds support for a field, record or stream, relies on a new fact about a format, or touches import and export. Covers lossless round trips, how format facts are found and recorded, and hostile files."
---

# Design files: read, keep, write

People open years of work in AltiCraft. A file must come back from a save exactly as good as it went in.

## Without loss
- A file opened and saved without edits comes back byte for byte. The round-trip test of every reader and writer checks this; keep it passing and extend it with the case you touched.
- Data AltiCraft does not understand is kept in the model as raw bytes and written back unchanged, in its original place and order. A reader never drops a record, a field or a stream because it does not recognise it.
- A change to one object rewrites that object only. Do not re-encode what the user did not touch: key order, letter case, empty fields and line ends of untouched text stay as they were.
- New objects are appended in the way the format expects; indexes other objects refer to are renumbered together or not at all.
- Files are written through a temporary file, a flush and one rename, so a crash leaves the old file or the new one. The first save over a file made by other software keeps a backup beside it.
- When AltiCraft cannot write something correctly, it refuses that save with a message that says why. It never writes a guess.

## Finding and recording a format fact
The rules on sources are in `docs/clean-room.md`, section 3, and `.agents/skills/alticraft-ground-rules/SKILL.md`. The method:

1. Start from files we generate or a contributor owns and released. The observer makes them; you read the bytes.
2. Compare groups: collect the values at each offset or key for two sets of objects that differ in one known property. The field is where the values differ consistently.
3. Confirm with one change: two files that differ by one known edit differ in the bytes that hold it.
4. Check the claim on every file in the fixture set and record the count ("619 of 619 pins point at their owner record").
5. Write the fact in `docs/formats/` with the files that show it, in the same PR as the code that relies on it.

Add a field to the model when it is read; add writing only when the field is edited. Never take a fact from a GPL implementation, the product's SDK, its install or its sample files.

## Hostile files
- A design file is untrusted input: cap sizes, counts, nesting and decompressed lengths before allocating; check every offset and index (`get()`, not `[i]`); require finite numbers. See `.agents/skills/alticraft-crash-safety/SKILL.md`.
- What cannot be read becomes a warning the user sees, with the rest of the file loaded and the unread part kept for writing back.
- Paths inside a project file are resolved inside the project's folder; a path that escapes it is reported, not followed.

## Import and export
- Fabrication outputs are checked against their public specifications, and by opening them in an independent viewer run as a separate program. Expected values in tests never come from AltiCraft's own output or from a commercial product (`.agents/skills/alticraft-tests/SKILL.md`).
- An export changes nothing in the design.

## Fixtures
- Small files that each exercise one thing, with their ATTRIBUTION.md row. Never a real product's design, a vendor's sample project or a library you do not own.
- `.gitattributes` keeps design files byte for byte in every checkout; a new file extension gets a line there.
