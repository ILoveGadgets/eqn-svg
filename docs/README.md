# About these documents

`specs/` holds the rules the crates follow. `notes/` holds records of the work: what was measured, what was decided and why. The notes are kept as they were written, and are not all kept up to date.

They were written while eqn-svg, grap-svg, the SICM corpus and the project's plans shared one repository. Paths in them are relative to that repository's root. Where a path is not in this repository, it is now here:

| Path in a note | Where it is now |
| --- | --- |
| `corpus/sicm/`, `tools/sicm/`, `docs/notes/eqn-signoff.html`, `docs/notes/sicm-5.1-notes.md`, `docs/notes/layout-review.md`, the cold-read notes | The `sicm-eqn-corpus` repository |
| `grap-svg/`, `corpus/grap/`, `tools/grap/`, `docs/specs/grap-svg-spec.md`, `docs/notes/grap-*.md` | The `grap-svg` repository |
| `docs/superpowers/` (designs and plans), `docs/notes/*-rulings.md`, `spikes/` | The `eqn-grap-dev` repository |
| `reference/` | Never tracked: MIT Press's HTML of the book, kept locally |

Stage names such as A4, A6 and B5, and task numbers, are those of the plans in `eqn-grap-dev`. D67 is a decision of the BCCB document format: what a tool writes to a terminal has its control characters shown as pictures.
