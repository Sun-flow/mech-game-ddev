---
title: treemom's choice of sliders for the number settings (Q412)
topic: decision
sources:
  - treemom, the refactor pass's questions page, 2026-12-20, her note on Q396: "is there no way to do settings like a continuous integer slider or something?"
  - treemom, decision card, 2026-12-20 20:25 UTC: chose "Sliders as shown" on "Build the six number settings as sliders, as in the mockup?"
updated: 2026-12-20
status: stable
---

# Sliders for the number settings

## Summary

The Settings screen showed every setting as a box with its value between two arrows, and each number moved in a step of its own: 1 for the percentages, 10 for the others (Q119).
treemom asked on Q396 whether a number could be a slider, and was shown a mockup before anything was built: the Display page as it is, the same page with sliders, and the numbers of the Controls page.
She chose "Sliders as shown", recorded as A183.

## Details

- The six number settings become sliders: the frame-rate cap, the interface scale, pan speed, zoom speed, rotation speed and camera easing.
- A slider is a track with a handle and the value in words at its right, inside the width the other controls have.
- A press or a drag on the track sets any whole number in the range; Left and Right change it by 1.
- "Off" is the left end of the frame-rate cap's slider.
- Settings that are on or off, or one of a list, keep their boxes with two arrows.
- The steps of Q119 go: no number setting has a step of its own.
- The other options on the card were to keep the boxes and to change the mockup first.

## Decision

A183, in `SPECS.md` 10.9 and 12.11.
