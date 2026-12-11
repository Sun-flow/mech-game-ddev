Mech Game Dev 0.2.0
===================

An auto-battler: each round you buy and place packs of units, then both
armies fight on their own. Play against another player over the internet,
or alone against the AI. Every match ends with the same result on both
computers, and each game checks that.

What changed in this version, and what is known not to work yet:
https://github.com/Sun-flow/mech-game-ddev/blob/main/PATCH_NOTES.md


Starting the game
-----------------

Windows 10 or 11 (64-bit): unzip the folder anywhere and double-click
mech-game.exe.

Linux (64-bit, x86-64): unzip, then in a terminal in that folder run

    ./mech-game

(if it does not start, run "chmod +x mech-game" once). The game needs a
desktop session with X11 or Wayland and graphics drivers with Vulkan or
OpenGL.

Nothing is installed. To remove the game, delete the folder, and the
folders listed under "Logs and settings" if you want them gone too.


Windows: the game is not signed
-------------------------------

This build carries no digital signature. On a PC with Smart App Control
switched on, Windows refuses to run it. Elsewhere Windows may show a
warning such as "Windows protected your PC" when you first start it; there
you can choose "More info", then "Run anyway".

The first time you host or join a match, Windows Firewall may ask whether
to allow mech-game.exe on your networks. Choose "Allow access" so the game
can connect to the other player.


Hosting a match
---------------

1. In the main menu choose Host match. The lobby opens and shows an
   invite code.
2. Press Copy and send the code to the other player, in any chat or
   message app.
3. When they have joined, both players press Ready, then the host presses
   Start match.

The host picks the match settings in the lobby: Terrain walls, Draft/ban
and, against the AI, the AI builder. You do not need to set up your router.


Joining a match
---------------

1. Copy the invite code the host sent you.
2. In the main menu choose Join match. If the code is on the clipboard it
   is filled in already; otherwise press Paste or type it.
3. Press Connect. The lobby opens; press Ready and wait for the host to
   start.

Both players need the same version of the game; if they differ, the Join
panel says which version each has.


Playing against the AI
----------------------

In the main menu choose Play against the AI, then press Ready and Start
match.


Logs and settings
-----------------

The game keeps its files in your user folders:

    Windows  settings  %APPDATA%\mech-game\config\settings.toml
             data      %APPDATA%\mech-game\data\
    Linux    settings  ~/.config/mech-game/settings.toml
             data      ~/.local/share/mech-game/

(On Linux, $XDG_CONFIG_HOME and $XDG_DATA_HOME are used instead of
~/.config and ~/.local/share when they are set.)

The data folder holds three folders:

    logs       events-DATE-INSTANCE.jsonl (the record of each match) and
               diag-DATE-INSTANCE.log (diagnostics); kept for 14 days
    matches    a file for each recent match, which the game can replay
    reports    a report written when the two games did not agree

Settings > Logging > Open data folder opens it. The logs name players by
seat only: no names, chat or addresses. If you report a problem, send the
files in logs and reports from that day.

Two copies running on one computer write separate logs by themselves
(the second is named main-2). Options: "--instance NAME" names a copy,
"--log-dir DIR" writes the logs to another folder, and "--replay FILE"
replays a file from matches.
An option the game does not understand makes it print the list of options
and quit. On Windows that text, like anything else the game prints, shows
only when its output is sent to a file or a pipe, for example:

    mech-game.exe --list-options > options.txt
