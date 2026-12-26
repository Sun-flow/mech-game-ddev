---
title: Threads test what they touched, GitHub runs the whole suite
topic: decision
sources:
  - treemom, project thread, 2026-12-26 21:28 UTC
updated: 2026-12-26
status: stable
---

# Threads test what they touched, GitHub runs the whole suite

## Summary

treemom asked why a thread ran every test, half an hour in a cloud container, before pushing a change of numbers.
From now on a branch runs the tests of what it touched and pushes; GitHub's checks run the whole suite, and the branch fixes what they report.
Which tests exist, and that every one passes before a merge, does not change.

## Details

> I like the idea of having github test the whole suite and report issues, rather than threads running them first. threads can test what they touched, but leave the rest for github.

What changes: `SPECS.md` 2.1 and 13.8 (A259), CQ1 in [definition-of-done.md](../definition-of-done.md), "Commands" and rule 9 in [setup.md](../setup.md), step 6 of [balance/README.md](../balance/README.md) and "Tests" in `DEVELOPING.md`.
"What they touched" is read as the tests of each crate the branch edited, and any test elsewhere it knows its change moves.
The comparison of golden digests is read as part of the suite GitHub runs: a branch runs it locally only to look into a difference the checks report.

## Open questions

None.

## Related

[setup.md](../setup.md), "Commands"; `SPECS.md` 13.8 and 13.9.
