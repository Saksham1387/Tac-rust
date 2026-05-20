-- Drop the unique constraint on room_id first (from previous migration)
ALTER TABLE games DROP CONSTRAINT IF EXISTS games_room_id_unique;

-- Drop foreign key + index for room_id on games
ALTER TABLE games DROP COLUMN IF EXISTS room_id;

-- Drop room_members and rooms tables
DROP TABLE IF EXISTS room_members;
DROP TABLE IF EXISTS rooms;
DROP TYPE IF EXISTS room_status;

-- Add a game_code column so users can share/join by code
ALTER TABLE games ADD COLUMN game_code VARCHAR(6) NOT NULL DEFAULT '';
CREATE UNIQUE INDEX idx_games_game_code ON games(game_code) WHERE game_code != '';

-- Make player_o_id nullable (game starts with only player X, player O joins later)
ALTER TABLE games ALTER COLUMN player_o_id DROP NOT NULL;

-- current_turn should be nullable (null while waiting for player O)
ALTER TABLE games ALTER COLUMN current_turn DROP NOT NULL;

-- Update game_status enum: we already have 'pending' which we'll use as 'waiting'
-- 'pending' = waiting for opponent, 'in_progress' = playing, 'completed' = done, 'abandoned' = left
