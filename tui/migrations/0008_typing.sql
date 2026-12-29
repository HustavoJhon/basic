-- Mecanografía: sesiones terminadas y aciertos por tecla.

CREATE TABLE typing_sessions (
    id          INTEGER PRIMARY KEY,
    drill       TEXT NOT NULL,
    wpm         REAL NOT NULL,
    accuracy    REAL NOT NULL,
    duration_ms INTEGER NOT NULL,
    characters  INTEGER NOT NULL,
    errors      INTEGER NOT NULL,
    finished_at INTEGER NOT NULL
);

CREATE INDEX idx_typing_sessions_finished ON typing_sessions (finished_at);

-- `key` es el carácter que había que escribir, no el que se pulsó.
CREATE TABLE typing_keys (
    key    TEXT PRIMARY KEY,
    hits   INTEGER NOT NULL DEFAULT 0,
    misses INTEGER NOT NULL DEFAULT 0
);
