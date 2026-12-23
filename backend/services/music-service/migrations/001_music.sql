CREATE TABLE IF NOT EXISTS music_tracks (
    number integer PRIMARY KEY CHECK (number BETWEEN 1 AND 90),
    metadata jsonb NOT NULL
);
