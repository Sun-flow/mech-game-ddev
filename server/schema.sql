-- The index of the upload service (SPECS.md R18.17, R22.8). The deploy runs
-- this file each time, so every statement can be run again.
--
-- One row for each stored feedback file. The object of a row is
-- feedback/YYYY/MM/DD/ID.json, the date being the first ten characters of
-- `received`.
CREATE TABLE IF NOT EXISTS feedback (
    received TEXT NOT NULL,           -- UTC, as 2026-12-22T10:20:30.123Z
    id TEXT NOT NULL PRIMARY KEY,     -- 16 hexadecimal digits
    game_version TEXT NOT NULL,
    form TEXT,                        -- from the file; NULL when not a short text
    kind TEXT,
    screen TEXT,
    rating_balance INTEGER,           -- 1 to 5, or NULL
    rating_feel INTEGER,
    rating_interface INTEGER,
    rating_look INTEGER,
    rating_performance INTEGER,
    rating_fun INTEGER,
    size INTEGER NOT NULL             -- bytes
);

CREATE INDEX IF NOT EXISTS feedback_received ON feedback (received);

-- One row for each stored match file (SPECS.md section 22, R22.8). The
-- object of a row is match/YYYY/MM/DD/ID.mgm. Several clients send the same
-- match, so `match_id` is not unique.
CREATE TABLE IF NOT EXISTS matches (
    received TEXT NOT NULL,           -- UTC, as 2027-01-01T10:20:30.123Z
    id TEXT NOT NULL PRIMARY KEY,     -- 16 hexadecimal digits
    game_version TEXT NOT NULL,       -- from the file's first field
    protocol INTEGER NOT NULL,        -- the protocol version of the file's header
    match_id TEXT NOT NULL,           -- the match ID, 32 hexadecimal digits
    layout INTEGER NOT NULL,          -- the layout's number, as the file says it
    size INTEGER NOT NULL             -- bytes of the body as sent
);

CREATE INDEX IF NOT EXISTS matches_received ON matches (received);
CREATE INDEX IF NOT EXISTS matches_match_id ON matches (match_id);
