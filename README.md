# Mech Game Dev

An auto-battler strategy game. Each round you have 60 seconds to spend gold on packs of units and on techs, and to place the packs on your side of the field. Then both armies fight on their own, with no orders from either player, and the loser of the round loses life points. Armies carry over and grow from round to round until one player's life points are gone.

Play against another player over the internet, or alone against the AI. Both computers run every battle themselves and check that they got the same result, so neither player's machine decides the outcome.

This is a playtest build, version 0.7.0. What changed in each version is in [PATCH_NOTES.md](PATCH_NOTES.md). If you want to build the game from source or work on it, read [DEVELOPING.md](DEVELOPING.md) instead.

## What you need

| | Windows | Linux |
| --- | --- | --- |
| System | Windows 10 or 11, 64-bit | x86-64 with glibc 2.39 or newer (for example Ubuntu 24.04 or later), and a desktop under X11 or Wayland |
| Graphics | Any graphics card or integrated graphics with up-to-date drivers | Drivers with Vulkan or OpenGL |
| To install | Nothing | Nothing |
| Online play | An internet connection; no router setup | An internet connection; no router setup |

## Download and install

1. Download the zip for your system from the [Releases page](https://github.com/Sun-flow/mech-game-ddev/releases):
   - Windows: `mech-game-0.7.0-windows-x86_64.zip`
   - Linux: `mech-game-0.7.0-linux-x86_64.zip`
2. Unzip it into any folder you like. Nothing else needs to be installed.

The zip holds the game program and a short `README.txt` with the same instructions as this page.

To remove the game, delete that folder. Its settings and logs are in a separate folder (see [Where the game keeps its files](#where-the-game-keeps-its-files)); delete that too if you want them gone.

## Start the game

**Windows:** double-click `mech-game.exe`.

**Linux:** in a terminal in the game's folder, run `./mech-game`. If it does not start, run `chmod +x mech-game` once and try again.

### Windows warnings on first start

This build is not signed, so Windows does not know who published it.

- **"Windows protected your PC":** choose **More info**, then **Run anyway**. Windows asks only the first time.
- **Smart App Control:** a PC with Smart App Control switched on refuses to run unsigned programs and offers no way past it. The game cannot be played on that PC until a signed build exists.
- **Windows Firewall:** the first time you host or join a match, Windows may ask whether to allow `mech-game.exe` on your networks. Choose **Allow access** so the game can connect to the other player.

## Play

The main menu has **Host match**, **Join match**, **Play against the AI**, **Settings** and **Quit**, and a **Display name** field. The game makes up a name such as "Player1234" the first time; type your own if you like. Your name is shown only to the players of your match, and it is sent to the developers only if you share your matches yourself (see [Share your matches](#share-your-matches)).

### Host a match

1. Choose **Host match**. The lobby opens and shows an invite code, a long line of letters and digits starting with `MG1`.
2. Press **Copy** and send the code to the other player in any chat or message app.
3. Pick the match settings: **Terrain walls** (off, one of five layouts, or random) and **Draft/ban** (each player bans up to 2 unit kinds before round 1).
4. When the other player has joined, both press **Ready**, then press **Start match**.

### Join a match

1. Copy the invite code the host sent you, all of it.
2. Choose **Join match**. If the code is on your clipboard it is filled in already; otherwise press **Paste** or type it.
3. Press **Connect**. In the lobby, press **Ready** and wait for the host to start.

Both players need the same version of the game. The version is shown in a corner of the main menu.

### Play against the AI

Choose **Play against the AI**. In the lobby you can set **Terrain walls** and **Draft/ban**, then press **Ready** and **Start match**. The AI's seat shows its level, **Easy**, **Medium** or **Hard**: click it, or press Left and Right on it, to change it. The game remembers the level you chose. Against the AI, the escape menu pauses the game.

### A round

| Phase | Time | What you do |
| --- | --- | --- |
| Ban (only with draft/ban on) | 30 s | Pick up to 2 unit kinds that nobody may buy this match |
| Build | 60 s | Buy up to 3 packs, place, move and rotate them in your deploy zone, buy techs, then press **Lock in**. When the timer runs out you are locked in as you are. |
| Battle | up to 3 min | Watch. Move the camera, inspect units, pick a battle speed (1x, 2x or 4x; the slower of the two players' choices is used) |
| Result | 4 s | See who won the round and how many life points it cost |

Each player starts with 3,000 life points and gets 200 gold in round 1, 400 in round 2, and so on; gold you do not spend carries over. Packs from earlier rounds stay on the field and can no longer be moved or sold.

You can **Surrender** or **Leave match** from the escape menu (Escape). On the Game over screen you can ask for a **Rematch** or **Save match file**.

### Controls

Every key below can be changed in **Settings > Controls**. Every screen also works by keyboard alone: Tab and Shift+Tab move between controls, Enter or Space activates, Escape goes back or opens the escape menu.

| Action | Keys | Mouse |
| --- | --- | --- |
| Move the camera | W A S D or the arrow keys | Drag with the right or the middle button |
| Rotate the camera | Q, E | |
| Zoom | = and - | Wheel |
| Centre the camera | Space | |
| Buy, select, move packs | | Left button; drag on empty ground to select several |
| Grab the selected packs | | Click one of them; click again to put them down, or right click to put them back |
| Deselect | Escape | Right click on the field |
| Rotate the selected packs | R | Middle click while grabbing or dragging them |
| Sell the selected packs | Z | |
| Undo | Ctrl+Z | |
| Show or hide the grid | G | |
| Next or previous pack | . and , | |
| Lock in | Ctrl+Enter | |
| Battle speed up or down | ] and [ | |
| Chat | T | |
| Rematch (Game over screen) | R | |
| Full screen on or off | F11 | |

## Settings

**Settings** opens from the main menu, the lobby, the escape menu and the Game over screen. Its pages are Display (windowed, borderless or exclusive full screen, monitor, vertical sync, frame-rate cap, interface scale), Controls, Interface, Network and Logging. Changes take effect when you press **Apply**, and are kept for the next start.

## Problems

| What you see | What to do |
| --- | --- |
| "That code is not valid. Check that you copied all of it." | Copy the whole invite code again; it starts with `MG1`. |
| "Could not reach the host. They may have closed the game." | Check that the host is still in the lobby, then press **Retry**. On Windows, check that the firewall allows `mech-game.exe`. |
| "The host is on version X and you are on version Y." | Both players download the same version. |
| "That match is full." or "That match has already started." | Ask the host for a new lobby. |
| "Could not start a session. Check your connection." | Check your internet connection and press **Retry**. |
| "Round not counted" or "Results differ" | The two computers got different battle results. The round is replayed once; if it happens again the match ends with no winner. Please report it with **Send feedback** (below). |
| Windows will not start the game | See [Windows warnings on first start](#windows-warnings-on-first-start). |

## Report a problem or give feedback

Press **Send feedback** on the main menu, in the escape menu or on Game over, or press **F8** on any screen. The screen has three forms, and **Form** at the top chooses one:

- **Your experience**: six optional ratings from 1 to 5, what you enjoyed, what frustrated or confused you, and what you would like added or changed.
- **Balance and units**: tick the units that seem too strong or too weak, and say why.
- **Report a problem**: what happened, how bad it was and how often it happens.

Answer what applies, then press **Send**.

**What Send does.** It saves one file in the `feedback` folder and uploads that same file to the game's developers over an encrypted connection. The file holds:

- your answers on the form shown;
- the game's version, your operating system (Windows or Linux) and the graphics backend;
- the time of the save, the screen you were on, the ID and round of the match if there was one, the name of the running copy (`main` when one copy runs), and whether the last run crashed;
- your settings without your display name, if **Settings** stays ticked;
- the logs, match file and reports you tick under **Attach**. The problem form starts with them ticked; the other two forms start with the logs unticked.

Nothing is sent until you press **Send**, and only the file you see named on the screen is sent, once for each press. The game does not send your display name or a file path with feedback, and makes no other connection of its own outside a match. The one exception is **Share matches** (below): while it is on, each finished match is sent, with your display name. The service sees the network address of the machine that sends, as any server does, and does not keep it.

**If you would rather not upload.** Press **Save only**. The game then saves the file and sends nothing, and offers two ways to send it yourself:

- **Send on GitHub** opens a new issue on this repository in your browser, filled in with your answers. Drag the file into the issue before you submit it. The page is public, and your GitHub name shows with what you post.
- **Send it myself** shows the file in its folder, so you can attach it to an email or a message the way your build's instructions say.

The same two ways are offered when the upload fails ("Could not send it"), next to **Try again**, and when the file is too large to upload (over 8 MiB even when compressed); the file is saved either way.

Please write no names, addresses or other personal details in the text boxes. The logs name players by seat only and hold no names or chat. A diagnostics log holds network addresses only when Settings > Logging > Network diagnostics was on; the screen marks that log and leaves it unticked.

If the game crashed or was closed by the system, the next start says "The game closed unexpectedly last time." on the main menu, and its **Send feedback** button opens **Report a problem** with the logs of that run attached.

## Share your matches

The game can send each match you finish to its developers, for improving and balancing the game. It is off until you say yes.

**How you are asked.** The first time the game opens, it asks "Share your finished matches with the game's developers, for improving and balancing the game?" once. **Share matches** turns it on for the matches you finish from then on. **No thanks** leaves it off, and the game does not ask again. You can change it at any time in **Settings > Network > Share matches**.

**What is sent.** A copy of the match file, over an encrypted connection, once, when the match ends: the game's version, the match's settings, your display name and the display names of the other players who share, which seats were people and which were the AI, every round's armies and each battle's result. The names of players who have not said yes are taken out of the copy, and it holds no chat, no network address, no file path and no time from your computer's clock. Nothing is sent for the tutorial, for a replay, or for a match that ended before a battle was fought.

**What to know before you say yes.**

- Your display name is sent with your matches, by your game and by the games of the other players of a match who share. Use one you are happy for the developers to see.
- Each player of an online match decides for themselves. Your game tells the other players' games whether you share, so that they know whether to keep your name; no screen shows your choice to the others. A match you played is sent by every player of it who shares, with your armies in it. Your name is in it only if you share too: if you said no, your name is never sent.
- If you turn **Share matches** off while you are in a match, your name is left out of the copies the others send when that match ends. Once you have left a match or lost the connection, a change no longer reaches the others: they go by what your game last told them.
- A sent match cannot be taken back.
- The service sees the network address of the machine that sends, as any server does, and does not keep it.
- Sending happens in the background and the game says nothing about it. If an upload fails, the game does not try again. The match file on your computer is not changed either way.

## Where the game keeps its files

| | Windows | Linux |
| --- | --- | --- |
| Settings | `%APPDATA%\mech-game\config\settings.toml` | `~/.config/mech-game/settings.toml` |
| Logs, match files, reports | `%APPDATA%\mech-game\data\` | `~/.local/share/mech-game/` |

The data folder holds `logs` (kept for 14 days), `matches` (recent matches, which the game can replay, named by who played, the mode, the date and the game's version; you can rename them, as long as the name still ends in `.mgm`), `reports` (written when the two computers did not agree) and `feedback` (the 20 newest feedback files).

## Options for testers

Start the game from a terminal with these after the program's name, for example `mech-game.exe --debug`:

| Option | What it does |
| --- | --- |
| `--debug` | Turns on the debug tools: an overlay (F3), a debug panel (F4, not in online matches) and the sync line during battles |
| `--instance NAME` | Names this copy, so two copies on one computer keep separate logs |
| `--log-dir DIR` | Writes the logs to another folder |
| `--replay FILE` | Replays a saved match file |

On Windows the game prints text only when its output goes to a file, for example `mech-game.exe --list-options > options.txt`.

## Licence

No licence has been chosen yet.
