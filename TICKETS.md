# Tickets

User reports from the web UI. The lead files each open `- [ ]` ticket into PLAN.md, marks it `- [~]` with the increment ids, and `- [x]` once they are done and its check passes (or `- [x] wontfix: why`).

- [~] T1 · goal change · urgent · 2026-12-10 09:39
  Goldens of screens that are still wrong (4-flags, 5-quirks, Br8kout title) are not ground truth and must not block fixes. Replace their exact-hash asserts (chip8-core/tests/goldens.rs, chip8-cli/tests/auto_test_suite.rs, any other) with a ratchet: the pixel mismatch against the Timendus reference image (or, for Br8kout, the expected brick wall) may not grow; lower the number in the same increment as each fix. Exact goldens come back only once a screen matches its reference. This overrides the earlier line in GOAL.md that says to re-record goldens only after the screen is right.
  -> (T1) ratchet flags/quirks goldens + (T1) ratchet br8kout goldens (PLAN.md, above the 4-flags fix).
