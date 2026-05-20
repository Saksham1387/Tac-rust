# Tac-Rust

![Tac-Rust gameplay screenshot](./platform-ss.png)

Tac-Rust is a tic-tac-toe game written in Rust, with a frontend for playing live games and a backend built around fast game-state updates.

The backend handles gameplay events directly and persists moves, game results, stats, and history to PostgreSQL as part of the live game flow.

## Features

- Real-time tic-tac-toe gameplay
- Direct backend move persistence
- Spectator support for watching active games
- Game history for reviewing previous matches
- User stats and persisted game records
- Rust backend with PostgreSQL-backed persistence

## Project Structure

- `backend/` - HTTP API, WebSocket handling, authentication, game routes
- `db/` - database models and migrations
- `frontend/` - Next.js frontend client
