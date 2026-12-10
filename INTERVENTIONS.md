# Interventions

Everything done to this project from outside the loop (by a human or by Claude Code). Project code is written only by the model; this file lists the rest so the result can be judged honestly. One line per change: date, who, what, why.

## Run 1 (2026-12-10) — same task as qwenchip-8 on a different model
Model: caveling-2-mini (local, this machine). Comparison target: qwenchip-8 run 2 (qwen4-35b-a3b). Starting state identical: `GOAL.md`, `.gitignore`, `roms/` (Timendus test suite 1-7, GPL-3.0; Br8kout and Danm8ku, CC0) with `roms/LICENSES.md`. Nothing else.
Loop rev at start: see the first banner in openloop.log. Compare runs with `openloop score`.

| Date | Who | What | Why |
|---|---|---|---|

## Head-to-head run (2026-12-10)
Same goal, same ROMs, same loop (rev a875cab), started at the same moment as qwenchip-8: the difference is the model ladder. Run 1 is tag `run1-archive`; its log is `~/runs/cavechip-8-run1.log`.
Goal changed by the user: the old goal required every Timendus test ROM to show its exact pass screen, quirks included (expert-level, cycle/quirk-exact work; both projects stalled there for many hours). The new goal: Br8kout and Danm8ku play in a terminal over SSH, checked headlessly; the IBM logo, corax+ and flags ROMs must pass; the quirks ROM is a non-goal. Starting state: the original start commit (GOAL.md replaced, .gitignore, roms/ with LICENSES.md); the loop state was cleared.
Loop since the earlier runs: ARCHITECTURE.md and MVP-first planning; lineage stall detection (local rethink rounds, then a read-only outside consultant, logged below automatically, then park); finished plan items archived; QA ignores bookkeeping slips; references from any public https host.

| Date | Who | What | Why |
|---|---|---|---|
| 2026-12-10 | Claude Code (asked by the user) | archived the previous run, new GOAL.md, reset to the start state, this section | head-to-head run on a fair goal |
