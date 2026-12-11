---
name: alticraft-performance
description: "Use when an AltiCraft change is slow, blocks the window, runs long work, or touches drawing, picking or document loading. Covers keeping the window thread free and measuring before claiming a speed-up."
---

# Performance and threads

AltiCraft has to stay smooth on an ordinary laptop with a large board open. Speed is a rule here, not a polish step.

## Do not block the window
- Work that can take long (loading a project, saving, a copper pour, a design rule check, an export) runs beside the window and is applied when done. The window keeps drawing and can cancel it.
- A person's edit made while long work runs goes first. A cancelled computation applies nothing.
- An export changes nothing in the design: it runs on a copy and nothing waits behind it.
- Never depend on wall-clock timing in a test.

## Drawing
- Draw what is visible. Cull by the view rectangle with a spatial index; do not walk every object of the board for each frame.
- Do not rebuild geometry that did not change: cache per object and invalidate only what an edit touched.
- At a zoom where an object is smaller than a pixel, draw less of it, not all of it invisibly.
- Picking and snapping use the same spatial index as drawing, not a second walk of the document.

## Measure before you claim a speed-up
- Profile first. Measure the same scene from `main` and from your branch, alternating runs, on a machine that is otherwise idle.
- Report medians with the range, the machine and the scene (how many tracks, pads, polygons). Say what was slow, why, the result, and how you checked that nothing else changed: the same objects drawn, the same bytes saved.
- A change to drawing, picking or loading comes with these numbers in the PR, before and after, even when it is not meant as a speed-up.
- A speed-up never skips work that decides a result. A design rule check, a pour or a net assignment uses exact geometry, not what was simplified for display.

## Memory
- Sizes and counts read from a file are capped before allocating (`.agents/skills/alticraft-crash-safety/SKILL.md`).
- Raw bytes kept for a lossless save are shared, not copied, when an object is duplicated in memory for undo.
