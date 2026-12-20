# The Interceptor's interception fades

| Table (SPECS.md 12.x) | Item | Stat | Old | New |
| --- | --- | --- | --- | --- |
| 12.4 | Interception | Chance to shoot down a rocket it shoots at | always | 100 points of 100, less 20 for each rocket that Interceptor has shot down in this battle, never under 20 |
| 12.4 | Interception | A rocket that is missed | none was | flies on; no Interceptor shoots at it again |
| 13.5 | `interceptor-v-artillery` | Band | win 65% to 90%, lose 20% or more | win 65% or more, lose 20% or more |

- Reason: Interceptors shut Artillery down: the counter check won 100% losing 19%, and treemom asked on Q407 for interception that fades and lets Artillery fire through; she chose these numbers from seven measured variants.
- Evidence: `mech-harness balance` before and after on release builds, the counter suite (24 battles a check), `mixes --seeds 1000` and `mixes --seeds 500 --budget 4000`.
  `interceptor-v-artillery` 100% with 32% lost (19% before).
  The Interceptor's worth 1.2 and 1.4 per 100 gold (2.0 and 2.0); the Artillery's -0.7 and 0.1 (-1.2 and -0.4).
  The counter suite meets 20 of 21 bands (19 before); `melee-v-shield` still misses (Q406).
  The numbers are those of the scratch run she chose from; the check's new band is a reading she has not confirmed.

| Effect | Value |
| --- | --- |
| Golden digests changed | yes, every one: the unit gains a field (CI compares with `main`, A144) |
| Versions raised | none in this pull request |
| Ships in version | 0.6.0 |
| Patch-notes row added | yes |
| Decision note | [the Interceptor's fading interception](../decisions/2026-12-20-interceptor-fading.md) |
