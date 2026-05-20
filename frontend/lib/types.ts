export type PlayerSymbol = "X" | "O";
export type CellValue = PlayerSymbol | null;
export type ServerBoard = CellValue[];

export interface AuthState {
  token: string;
  userId: string;
  username: string;
}

export interface GameState {
  board: CellValue[];
  mySymbol: PlayerSymbol | null;
  currentTurnId: string | null;
  winner: CellValue | "draw" | null;
  winLine: number[] | null;
  myPlayerId: string | null;
  isSpectator: boolean;
}

export interface GameListItem {
  gameId: string;
  gameCode: string;
  status: string;
  creatorUsername: string;
  createdAt: string;
}

export interface GameHistoryItem {
  gameId: string;
  gameCode: string;
  opponentUsername: string;
  result: string;
  playedAt: string;
  moves: number;
}

export interface UserStats {
  userId: string;
  username: string;
  gamesPlayed: number;
  wins: number;
  losses: number;
  draws: number;
  currentStreak: number;
  longestStreak: number;
  winRate: number;
}

export type ServerEvent =
  | { type: "Welcome"; player_id: string }
  | { type: "GameStarted"; board: ServerBoard; current_turn: string; symbols: Record<string, PlayerSymbol> }
  | { type: "MoveMade"; board: ServerBoard; current_turn: string | null }
  | { type: "GameWon"; winner: string; board: ServerBoard }
  | { type: "GameDraw"; board: ServerBoard };

export const API = "http://127.0.0.1:8080";
export const WS_URL = "ws://127.0.0.1:8080/ws";
export const GOOGLE_CLIENT_ID = process.env.NEXT_PUBLIC_GOOGLE_CLIENT_ID ?? "";
export const GOOGLE_REDIRECT_URI =
  process.env.NEXT_PUBLIC_GOOGLE_REDIRECT_URI ??
  `${API}/api/v1/sessions/oauth/google`;
export const GOOGLE_OAUTH_CALLBACK_PATH = "/auth/oauth/google";

export const WIN_COMBOS = [
  [0, 1, 2], [3, 4, 5], [6, 7, 8],
  [0, 3, 6], [1, 4, 7], [2, 5, 8],
  [0, 4, 8], [2, 4, 6],
];

export const INITIAL_GAME: GameState = {
  board: Array(9).fill(null),
  mySymbol: null,
  currentTurnId: null,
  winner: null,
  winLine: null,
  myPlayerId: null,
  isSpectator: false,
};

export function findWinLine(board: CellValue[]): number[] | null {
  for (const combo of WIN_COMBOS) {
    const [a, b, c] = combo;
    if (board[a] && board[a] === board[b] && board[a] === board[c]) return combo;
  }
  return null;
}

export function authHeaders(token: string) {
  return { Authorization: `Bearer ${token}`, "Content-Type": "application/json" };
}

export function loadAuth(): AuthState | null {
  try {
    const raw = localStorage.getItem("tac_auth");
    return raw ? JSON.parse(raw) : null;
  } catch {
    return null;
  }
}

export function saveAuth(auth: AuthState) {
  localStorage.setItem("tac_auth", JSON.stringify(auth));
}

export function clearAuth() {
  localStorage.removeItem("tac_auth");
}

export function buildGoogleOAuthUrl() {
  const url = new URL("https://accounts.google.com/o/oauth2/v2/auth");
  url.searchParams.set("client_id", GOOGLE_CLIENT_ID);
  url.searchParams.set("redirect_uri", GOOGLE_REDIRECT_URI);
  url.searchParams.set("response_type", "code");
  url.searchParams.set("scope", "openid email profile");
  url.searchParams.set("state", GOOGLE_OAUTH_CALLBACK_PATH);
  url.searchParams.set("access_type", "offline");
  url.searchParams.set("prompt", "select_account");
  return url.toString();
}
