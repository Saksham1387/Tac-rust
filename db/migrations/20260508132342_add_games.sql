CREATE TYPE game_status AS ENUM ('pending', 'in_progress', 'completed', 'abandoned');

CREATE TABLE IF NOT EXISTS games (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    player_x_id UUID NOT NULL REFERENCES users(id),
    player_o_id UUID NOT NULL REFERENCES users(id),
    status game_status NOT NULL,
    winner CHAR(1) CHECK (winner IN ('X', 'O')),
    current_turn CHAR(1) NOT NULL CHECK (current_turn IN ('X', 'O')),
    board TEXT NOT NULL,
    moves_count INTEGER NOT NULL DEFAULT 0,
    started_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    ended_at TIMESTAMP WITH TIME ZONE
);

CREATE INDEX idx_games_status_winner ON games(status, winner);
CREATE INDEX idx_games_player_x ON games(player_x_id);
CREATE INDEX idx_games_player_o ON games(player_o_id);

CREATE TABLE IF NOT EXISTS moves (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    game_id UUID NOT NULL REFERENCES games(id) ON DELETE CASCADE,
    player_id UUID NOT NULL REFERENCES users(id),
    symbol CHAR(1) NOT NULL CHECK (symbol IN ('X', 'O')),
    position INTEGER NOT NULL CHECK (position >= 0 AND position <= 8),
    move_no INTEGER NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    UNIQUE (game_id, move_no),
    UNIQUE (game_id, position)
);

CREATE INDEX idx_moves_game_id ON moves(game_id);

CREATE TABLE IF NOT EXISTS user_stats (
    user_id UUID PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    games_played INTEGER NOT NULL DEFAULT 0,
    games_won INTEGER NOT NULL DEFAULT 0,
    games_lost INTEGER NOT NULL DEFAULT 0,
    games_drawn INTEGER NOT NULL DEFAULT 0,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);
