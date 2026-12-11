<p align="center">
  <img src="assets/branding/logo/alticraft-mark.svg" width="120" height="120" alt="AltiCraft logo: a letter A built as a three-layer circuit board" />
</p>

<h1 align="center">AltiCraft</h1>

<p align="center">
  <strong>Electronics design: an open-source, clean-room schematic capture and PCB layout suite, built in pure Rust.</strong><br />
  Schematics, boards, libraries and fabrication outputs in one native app<br />
  that opens the projects you already have. Open source, offline, and yours.
</p>

<p align="center">
  <img alt="100% Rust" src="https://img.shields.io/badge/100%25-Rust-b7410e?style=flat-square&logo=rust" />
  <img alt="Licence: MIT OR Apache-2.0" src="https://img.shields.io/badge/licence-MIT%20OR%20Apache--2.0-3a3a3a?style=flat-square" />
  <img alt="Status: early development" src="https://img.shields.io/badge/status-early%20development-d69e2e?style=flat-square" />
</p>

<p align="center">
  <a href="#what-alticraft-is">What it is</a> ·
  <a href="#status">Status</a> ·
  <a href="#principles">Principles</a> ·
  <a href="ROADMAP.md">Roadmap</a> ·
  <a href="CONTRIBUTING.md">Contributing</a> ·
  <a href="#licence">Licence</a>
</p>

## What AltiCraft is

AltiCraft is a desktop application for designing electronics: you draw a schematic, place and
route a board, manage your component libraries, and produce the files a manufacturer needs. It is
written from the ground up in Rust, with no code, artwork or libraries taken from any other
design tool.

It is built for engineers who already have years of work in existing project files. AltiCraft
reads and writes those files directly instead of converting them, and it keeps every part of a
file it does not yet understand, so opening and saving a design never damages it.

## Status

AltiCraft is in early development. This repository holds the project's rules, licences and
contribution setup, and the first crate: [`alticraft-core`](crates/alticraft-core), the units and
plane geometry the rest is built on. The application itself is published here as it becomes
ready; until then there is no program to download or run.

What the first releases aim for is in [ROADMAP.md](ROADMAP.md).

## What we are building

- **Schematic capture:** multi-sheet schematics with wires, buses, net labels, ports and power
  objects, live connectivity, annotation and electrical rule checks.
- **PCB layout:** the layer stack, placement, interactive routing, copper pours, design rule
  checks and a 3D view of the board.
- **Libraries:** symbol and footprint editors, a footprint wizard, and integrated libraries that
  tie a symbol to its footprints and models.
- **Fabrication outputs:** Gerber and drill files, a bill of materials and pick-and-place data.
- **Your existing projects:** Altium Designer project, schematic, board and library files
  (`.PrjPcb`, `.SchDoc`, `.PcbDoc`, `.SchLib`, `.PcbLib`, `.IntLib`) open and save without loss.
- **Scripts and AI agents:** a headless command line and an automation interface that run the
  same commands as the window.

## Principles

- **Never lose a design.** A file opened and saved without edits comes back byte for byte. Data
  AltiCraft does not understand is kept and written back unchanged.
- **Never crash.** A design tool holds someone's work. Bad input produces an error message, not a
  lost session.
- **Fast on modest hardware.** Large boards stay smooth on an ordinary laptop.
- **Everything is a command.** Whatever a person can do in the window, a script or an agent can
  do through the same command.
- **Clean room.** Behaviour comes from public documentation and from analysing files we own.
  Nothing is copied from another product, and no GPL, LGPL or AGPL code is read or used. The
  rules are in [docs/clean-room.md](docs/clean-room.md).

## Contributing

Help is welcome once the source is here. [CONTRIBUTING.md](CONTRIBUTING.md) has the rules that
aren't negotiable and how to send a change. AI coding agents start from
[AGENTS.md](AGENTS.md), which routes to a short skill in [`.agents/skills/`](.agents/skills/README.md)
for each kind of work.

To report a security problem, use the private channel in [SECURITY.md](SECURITY.md).

## Disclaimer

AltiCraft is provided as is, without warranty. Schematics, layouts, rule checks and fabrication
outputs can be wrong; a qualified person must check them before anyone relies on them. See
[DISCLAIMER.md](DISCLAIMER.md).

## Licence

AltiCraft's code is licensed under either of the [MIT License](LICENSE-MIT) or the
[Apache License, Version 2.0](LICENSE-APACHE), at your option. By contributing you agree that
your contribution is licensed the same way.

The AltiCraft name and logo are not under those licences; they are under the
[AltiCraft Brand Licence](LICENSE-BRAND). If you publish a fork or a modified build, give it its
own name and logo. Third-party material and credits are in [NOTICE](NOTICE) and
[ATTRIBUTION.md](ATTRIBUTION.md).

AltiCraft is an independent project. It is not affiliated with, sponsored by or endorsed by
Altium or any other vendor of electronics design software. Product names are trademarks of their
owners and appear only to describe compatibility.
