# Package 60: three feedback forms, Send, and the repaired "Send on GitHub"

| Type | Area | Change |
| --- | --- | --- |
| New | Screens | The Feedback screen has three forms: "Your experience", which it opens on, "Balance and units" and "Report a problem". Each keeps its own answers while the screen is open. |
| New | Screens | "Your experience" asks for six ratings, what you enjoyed, what frustrated or confused you, anything specific, and what you would like added or changed. |
| New | Screens | "Balance and units" lets you tick the units that felt too strong and too weak, and say why and what you would change. |
| New | Screens | Send uploads your feedback to the game's developers and keeps a copy on your disk. Nothing is sent until you press Send. "Save only" saves the file as before, and you can still send it yourself. |
| Changed | Screens | "Report a problem" holds only the four kinds of problem and no ratings. After a crash, the offer to send feedback opens on it. |
| Fixed | Screens | On Windows, "Send on GitHub" opens the issue page in your browser. It opened a File Explorer window. |

| Area | Issue | Workaround |
| --- | --- | --- |
| Screens | Send needs a direct internet connection: behind a proxy it reads "Could not send it". | Press "Send on GitHub" or "Send it myself" on that message. |
| Screens | A feedback file is compressed before it is sent, so about 25 MB of ticked logs fit; one still over 8 MB compressed is saved but not sent. | Untick a log and press Send again, or send the file yourself. |
