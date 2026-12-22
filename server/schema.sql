-- The index of the upload service: one row for each stored feedback file
-- (SPECS.md R18.17). The object of a row is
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
