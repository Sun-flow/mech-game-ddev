# Playtest 3: the choices behind SPECS.md section 18

| # | Question | Proposed default |
| --- | --- | --- |
| Q426 | The Echo becomes one unit per pack with its attack speed raised by 66% (B0.19). Which HP, damage and burst radius does the single Echo get? | 1,600 HP, 240 damage, 1.0 attacks per second, splash radius 15 to 20: the strongest of three sets measured, at -2.7 and -3.4 per 100 gold where today's pair is at -4.3 and -3.8. Section 18.2 is written on it. |
| Q427 | The Sentinel's new tech bursts it into crawlers when it dies (B0.20). What are crawlers, and how many appear? | Chaff, as Scavenge spawns them, 4 for each Sentinel. Section 18.3 is written on it. |
| Q428 | A right click sells a tech bought in this build phase (B0.19). Does it also take back a pack's level bought in this build phase? | Yes: a right click on Level up. Section 18.4 is written on it. |
| Q429 | The tech marks above a pack: one small tile per tech the owner has for the kind, or one badge with a count? | One tile per tech, with its level. Section 18.5 is written on it. |
| Q430 | "a toggleable menu setting (default on) to disable unit names": are pack names hidden or shown when the game is first started? | Hidden: the setting Pack names starts off, and a hovered or selected pack still shows its name. Section 18.5 is written on it. |
| Q431 | The more obvious time warning: a large countdown in the upper middle of the field, or a banner under the top bar? | The large countdown, for the last 15 seconds, which takes no clicks. Section 18.7 is written on it. |
| Q432 | How is a feedback file sent: uploaded by the game when the player presses Send, with or without the GitHub button, or only the GitHub button repaired? | Uploaded on Send, "Send it myself" as the fallback, the GitHub button removed. Section 18.9 is written on it. |
| Q433 | Where does the upload service run, and on whose account? | A Cloudflare Worker with object storage and an index database, on an account treemom owns; the match-file route of the AI builder's later stage joins the same service. Section 18.9 is written on it. |
| Q434 | Which feedback form types are there? | Two: "Your experience", the default, and "Report a problem". Section 18.9 is written on it. |
| Q435 | What does the experience form ask? | Six ratings, then four texts: enjoyed, frustrated or confused, anything specific, added or changed. Section 18.9 is written on it. |
| Q436 | The spending chart that replaces Tech share: bars of gold, or bars of equal height that show only the shares? | Bars of gold, one row per player, with the shares in the text of the focused round. Section 18.8 is written on it. |
| Q437 | Do the round and match charts gain a switch between damage dealt, damage soaked and kills? | Yes. Section 18.8 is written on it. |
| Q438 | What form does the tutorial take: a guided match, pages of text and pictures, or both? | A guided match against the AI with a coach panel, offered at the first start. Section 18.10 is written on it. |
