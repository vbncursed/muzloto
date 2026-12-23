-- Every row owns a complete room, its idempotency records, and its game history.
-- Ending a room replaces that snapshot with a small tombstone to prevent code reuse.
CREATE TABLE IF NOT EXISTS game_rooms (
    code text PRIMARY KEY CHECK (code ~ '^[0-9]{6}$'),
    snapshot jsonb NOT NULL,
    updated_at timestamptz NOT NULL DEFAULT now()
);

-- Resolve a retried CreateRoom even though the client never received its room number.
CREATE TABLE IF NOT EXISTS room_sessions (
    token_digest bytea PRIMARY KEY CHECK (octet_length(token_digest) = 32),
    code text NOT NULL REFERENCES game_rooms (code)
);

CREATE TABLE IF NOT EXISTS bingo_cards (
    number integer PRIMARY KEY CHECK (number BETWEEN 1 AND 40),
    cells jsonb NOT NULL CHECK (jsonb_array_length(cells) = 36)
);
