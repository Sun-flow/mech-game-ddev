---
title: The Summoner summons every 10 seconds, and a tech takes a second off per level
topic: decision
sources:
  - treemom, project thread, 2027-01-02 13:32 UTC
updated: 2027-01-02
status: stable
---

# The Summoner summons every 10 seconds, and a tech takes a second off per level

## Summary

Since every action takes twice as long (A253) a battle lasts twice the ticks, and a Summoner, whose 7 seconds did not change, summons twice the groups in it.
treemom found it overtuned and gave the change herself.

## Her words

"summoner seems overturned, we should increase the base spawn time and add a tech with 3 levels that takes 1 second off the spawn time. let's start with 10s spawn instead of 7 and see how it fares."

## Decision

A281: a Summoner's timer starts again at 300 ticks, 10 seconds, where it was 210.
A new tech for the Summoner, number 53, has three levels, and each level takes 30 ticks, 1 second, off that time: 9, 8 and 7 seconds.
The first group still comes in the battle's first tick, and the Thrall's numbers of A239 stand.
"See how it fares": the number is a first one, to be looked at again after it is played.

## Readings, hers to change

- Each of the three levels takes 1 second off, so the third level gives the 7 seconds of before; the other reading, 1 second in all over three levels, would make a level a third of a second.
- The tech's name, "Swift Summoning", and its text, "It summons its Thralls 1 second sooner.", are ours (Q484).
- It is a behaviour tech with levels, as Lingering Ground is: the time is not a stat, and it is read when the timer starts again.
- Its price is every tech's (R8.22): the kind's next tech price, each level counting as a tech.

## What changes

- `SPECS.md` R8.1, R21.14, sections 6.5, 7.2, 9.3, 10.4, 10.5, 12.3, 12.4, 12.16 and 12.19, AC12 and AC140.
- Balance entry [2027-01-02-summoner-summons-every-10-seconds.md](../balance/2027-01-02-summoner-summons-every-10-seconds.md).

## Related

- [The Thrall's numbers after package 79's measurement](2026-12-23-summoner-numbers.md).
