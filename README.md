# Tac-Rust

![Tac-Rust gameplay screenshot](./platform-ss.png)

Tac-Rust is a tic-tac-toe game written in Rust, with a frontend for playing live games and a backend built around fast game-state updates.

The backend uses a queue-oriented architecture for player moves so game actions can be accepted quickly and processed reliably. This keeps the gameplay path lightweight while still supporting persistent records and asynchronous processing.

## Features

- Real-time tic-tac-toe gameplay
- Fast move handling through a queue-based architecture
- Spectator support for watching active games
- Game history for reviewing previous matches
- User stats and persisted game records
- Rust backend with PostgreSQL-backed persistence

## Project Structure

- `backend/` - HTTP API, WebSocket handling, authentication, game routes
- `db/` - database models and migrations
- `db-processor/` - queued game processing and persistence worker
- `frontend/` - Next.js frontend client
