# Clean room: sources, assets and fixtures

AltiCraft is written independently of every other electronics design product. This page says
where knowledge may come from, what may be committed, and how each piece is recorded. `AGENTS.md`
carries the short form (rules 4 to 7 and 14).

The key words MUST, MUST NOT, SHOULD, SHOULD NOT and MAY are used as in RFC 2119 and RFC 8174.

A statement that code is clean-room is not evidence. A reviewer who finds code shaped like
another implementation asks about it before merging.

## 1. Where knowledge comes from

You MUST learn only from:

- public specifications and standards, and their conformance material;
- public documentation: help pages, published screenshots, tutorial videos;
- papers and textbooks;
- behaviour specifications written as section 2 describes;
- file analysis as section 3 describes.

You learn behaviour and ideas only. You MUST NOT copy another product's code, string tables, help
text, interface wording, icons, artwork, templates, rule sets, component libraries or sample
projects, in tests and fixtures too.

You MUST NOT use remembered knowledge of a proprietary product's internals, such as SDK class
names, internal ids or persistence details. A fact that no public source, behaviour specification
or recorded file evidence shows does not go in.

You MAY follow another product's layout, key bindings and conventions so that people who know it
feel at home. Every icon, control, colour and font is drawn or chosen by us; nothing is traced or
sampled from another product's screens.

## 2. Observing a proprietary tool

Two roles keep what is learned from a tool apart from the code. One agent session MUST NOT take
both.

**Observer.** A person or agent that operates the tool. The observer:

- runs it only with inputs we generate or a contributor owns;
- writes a behaviour specification of what a user sees and does: screens, controls, results;
- MUST NOT instrument it: no tracing, debugging, memory or traffic inspection;
- MUST NOT read, disassemble, decompile or copy anything inside its install, and MUST NOT copy
  its libraries, templates, examples, fonts or plug-ins.

**Implementer.** A person or agent that writes code. The implementer MUST NOT operate the tool or
read its install. The implementer works from behaviour specifications, public documentation and
the format notes in `docs/formats/`.

Screenshots and recordings of a proprietary tool stay in the gitignored `plan/` folder. They are
not committed, published or attached to issues and pull requests.

## 3. File formats without a public specification

Some formats AltiCraft reads have no public specification. For those:

- The container and any public part come from the public specification (for example Microsoft's
  [MS-CFB] for compound files). Record the specification and its edition.
- The rest comes from analysing files that we generate or that a contributor owns and has
  released for this purpose: comparing files, counting values, and comparing a file before and
  after one known change. The observer makes the files; the implementer reads the bytes.
- Each fact is written down in `docs/formats/` with the files that show it and how many of them
  agree, before or in the same change as the code that relies on it.
- You MUST NOT take a format fact from the source code of a GPL, LGPL or AGPL implementation, or
  from documents written from that source. You SHOULD NOT take one from any other implementation's
  source either; a permissively licensed format description MAY be used when its licence is
  recorded with the fact.
- You MUST NOT take a format fact from the product's SDK, its install, or sample files shipped
  with it.

A reader keeps what it does not understand and writes it back unchanged, so an incomplete
description never destroys data (`AGENTS.md` rule 8).

## 4. Code we do not read

You MUST NOT read, copy, port or link GPL, LGPL or AGPL code. In this field that includes KiCad,
LibrePCB, Horizon EDA, gEDA and Lepton EDA, pcb-rnd, FreeRouting and Fritzing, and importers and
exporters that live in them. "Read" includes headers, patches, code review pages and documents
that annotate the source.

Such a tool MAY run as a separate program, as a black box: to produce a fixture from our own
input, or to check that a file we wrote opens. Nothing from it is linked, bundled or shipped.

Dependencies use the licence allowlist in `deny.toml`. Code copied or ported from a permissively
licensed project keeps its copyright and licence notice and gets an ATTRIBUTION.md row with its
source, commit and licence.

This rule cannot be repaired after the fact. If you are unsure where something came from, leave
it out and ask on the issue.

## 5. Assets, libraries and fixtures

An asset is any non-code material the project includes, ships or shows: images, icons, fonts,
themes, templates, sample designs, symbols, footprints, 3D models, rule sets. It includes bytes
embedded in code.

Every asset MUST be one of:

- original work by a contributor who owns it and licenses it under the repository's licence;
- openly licensed material taken from its original source, with the exact version recorded.

You MUST NOT use an asset from a proprietary product, its installer, website or documents. This
includes traced, redrawn or lookalike copies, also as a placeholder.

Symbol, footprint and 3D model libraries keep their own licences. Record the source, revision
and licence in the pull request and in ATTRIBUTION.md, and do not embed a library in the
application by default. Manufacturer data sheets are not openly licensed: draw a footprint from
the dimensions, do not paste the drawing.

A fixture is a file tests read. A fixture MUST be one of:

1. a file we generate with a committed script from our own inputs;
2. a file others published for testing or reuse, obtained from its original source, committed
   only when its licence allows it;
3. a file a person made, with any tool they hold a licence for, when that person owns it,
   releases it under the repository's licence, and it embeds no third-party libraries, fonts,
   models or personal data.

A real product's design files are private. You MUST NOT commit a file from anyone's disk that is
not one of the three, and you SHOULD remove names, addresses and part sources from a released
design before it becomes a fixture.

Every asset and fixture gets its ATTRIBUTION.md row in the same change: path, author, source
with version, licence, and how it was made.

## 6. Names

Our features use our own names. A feature name MUST NOT be another company's trademarked product
or feature name; describe the feature in ordinary words. Command ids are our own: dotted,
lower-case `<area>.<thing>[.<variant>]`.

These stay accurate: the names of file formats we support, names inside a user's own documents,
and factual compatibility statements ("opens `.SchDoc` files") in help and import messages. No
other company's logo or icon is used, and no promotional comparison.

This is a naming policy, not legal advice or trademark clearance.

## 7. When something is wrong

If an asset's, fixture's or fact's origin or licence is unclear, leave it out and draw, generate
or derive a replacement, or ask on the pull request.

If you find something that breaks these rules, remove it from the repository and from every
output in a pull request, and say there what it was and where it came from.
