# AltiCraft roadmap

The short version, for people who want to know where AltiCraft is going. It lists goals in the
order we plan to reach them. It is a plan, not a promise, and it carries no dates.

## What AltiCraft is

AltiCraft is open-source schematic capture and PCB layout written in Rust. You draw a schematic,
lay out a board, manage libraries and produce manufacturing files. It opens existing project
files without converting them, and it has a command line and an automation interface so that
scripts and AI agents can run the same commands you use.

## Where it stands

Early development. The repository has the first crate, `alticraft-core` (lengths, points and
rectangles). The application has not been published here yet; "works today" lists start when it
is.

## The path to 1.0

The 1.0 milestone is one complete job: take a real two- to four-layer design from schematic to
board, and produce fabrication files that a board manufacturer accepts without remarks.

1. **Foundation.** The document model, undo and redo for every change, reading and writing
   project, schematic, board and library files without loss, and a fast viewer for all of them.
2. **Schematic editor.** Placing parts from libraries, wires, buses, net labels, ports and power
   objects, multi-sheet projects, live connectivity, annotation and electrical rule checks.
3. **Libraries.** Symbol and footprint editors, a footprint wizard for common packages, and
   integrated libraries.
4. **Board editor.** The layer stack, placement, interactive routing, copper pours with thermal
   reliefs, design rules and their checks, and synchronising the board with the schematic.
5. **Fabrication outputs.** Gerber and drill files, a bill of materials, pick-and-place data and
   assembly drawings. This completes 1.0.

## After 1.0

- **3D and mechanical exchange:** a 3D view of the board with component bodies, and STEP import
  and export.
- **Larger designs:** differential pairs and length tuning, more routing modes, multi-board
  devices in one project.
- **A native file format:** open, documented, friendly to version control and robust against
  crashes.
- **Checks you can extend:** engineering checks as scripts, so a team can add its own rules.

## Throughout

These are not phases; every change has to keep them true.

- A file opened and saved without edits comes back byte for byte.
- The application does not crash on bad input.
- Large boards stay smooth on modest hardware.
- Everything in the window is also a command for scripts and agents.

## How to follow along

Work is tracked in [GitHub issues](https://github.com/netlist-labs/alticraft/issues) and grouped
by [milestone](https://github.com/netlist-labs/alticraft/milestones). To help, read
[CONTRIBUTING.md](CONTRIBUTING.md).
