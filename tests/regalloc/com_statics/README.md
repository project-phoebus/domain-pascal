# Program statics held in registers: /com survey data (bead domain-pascal-46wh)

Data behind codegen-patterns 12.5, "A program's own variables", and the
open item (5) of bead domain-pascal-46wh (the candidates Apollo leaves in
memory), kept for a later fit of the register model's spill cost
(docs/register-model.md, B, step 4).

- `features-07aa269.txt`: one line per candidate of each /com body that
  ../source has (its sources as of 2026-11-26), from dpc 07aa269 with
  `debug-dump.patch` applied and `DPC_DEBUG_STATICS=1`: loads, plain
  pushes, stores (constant, call result), references in loops, addresses
  passed, and whether dpc holds it.
- `com-07aa269-ranges.txt`: ../source's `tools/coff_compare.py` lines for
  those programs (routine addresses and sizes in the images).
- `com-before-2w9l.txt`, `com-after-46wh.txt`: per-routine similarity
  before c4b28a2 and after f3cf89a.
- `survey.py` (run from the repository root): classifies each candidate in
  the SR10.2 image (held when its only direct `(d,A5)` uses are register
  moves) and lists the disagreements with dpc and the reference counts.
  `cdis.sh` disassembles a /com binary's text at its address.

Finding (2026-11-26): 20 candidates the image keeps in memory and dpc
holds; no per-variable feature separates them (identical use patterns
are held in one body, in memory in another); they cluster in bodies with
many candidates, so register pressure with a spill choice.
