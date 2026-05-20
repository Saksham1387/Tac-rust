"use client";

import { useCallback, useEffect, useRef, useState, Suspense } from "react";
import { useRouter, useSearchParams } from "next/navigation";
import { useAuth } from "@/lib/auth-context";
import { Nav } from "@/components/nav";
import { XIcon, OIcon } from "@/components/icons";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent } from "@/components/ui/card";
import type { CellValue, GameState, PlayerSymbol, ServerEvent } from "@/lib/types";
import { INITIAL_GAME, WS_URL, findWinLine } from "@/lib/types";
import { Copy, Check, Eye } from "lucide-react";

function PlayContent() {
  const { auth, isLoading } = useAuth();
  const router = useRouter();
  const searchParams = useSearchParams();
  const gameCode = searchParams.get("gameCode") ?? "";
  const isSpectator = searchParams.get("spectate") === "true";

  const [phase, setPhase] = useState<"waiting" | "playing" | "finished">("waiting");
  const [game, setGame] = useState<GameState>({ ...INITIAL_GAME, isSpectator });
  const [statusText, setStatusText] = useState("");
  const [moveHistory, setMoveHistory] = useState<string[]>([]);
  const [copied, setCopied] = useState(false);

  const wsRef = useRef<WebSocket | null>(null);
  const prevBoardRef = useRef<CellValue[]>(Array(9).fill(null));
  const myPlayerIdRef = useRef<string | null>(null);

  useEffect(() => {
    if (!isLoading && !auth) router.replace("/");
  }, [auth, isLoading, router]);

  const appendMoveFromDiff = useCallback((oldBoard: CellValue[], newBoard: CellValue[]) => {
    const diffIdx = newBoard.findIndex((cell, i) => cell !== oldBoard[i]);
    if (diffIdx !== -1 && newBoard[diffIdx]) {
      const sym = newBoard[diffIdx];
      const row = Math.floor(diffIdx / 3);
      const col = diffIdx % 3;
      setMoveHistory((prev) => [...prev, `${sym} → ${["A", "B", "C"][row]}${col + 1}`]);
    }
  }, []);

  const handleIncomingMessage = useCallback(
    (raw: string) => {
      let event: ServerEvent;
      try { event = JSON.parse(raw); } catch { return; }

      switch (event.type) {
        case "Welcome": {
          myPlayerIdRef.current = event.player_id;
          setGame((prev) => ({ ...prev, myPlayerId: event.player_id }));
          break;
        }
        case "GameStarted": {
          const board = event.board.map((c) => c ?? null) as CellValue[];
          const myId = myPlayerIdRef.current!;
          const mySymbol = isSpectator ? null : (event.symbols[myId] ?? null);
          prevBoardRef.current = board;
          setGame({
            board,
            mySymbol,
            currentTurnId: event.current_turn,
            winner: null,
            winLine: null,
            myPlayerId: myId,
            isSpectator,
          });
          setPhase("playing");
          setMoveHistory([]);
          setStatusText(isSpectator ? "Spectating — X goes first" : "Game on — X goes first");
          break;
        }
        case "MoveMade": {
          const board = event.board.map((c) => c ?? null) as CellValue[];
          const winLine = findWinLine(board);
          appendMoveFromDiff(prevBoardRef.current, board);
          prevBoardRef.current = board;
          setGame((prev) => {
            if (prev.isSpectator) {
              setStatusText("Spectating…");
            } else {
              const isMyTurn = event.current_turn === prev.myPlayerId;
              const turnSymbol = isMyTurn ? prev.mySymbol : (prev.mySymbol === "X" ? "O" : "X");
              setStatusText(`${turnSymbol}'s turn`);
            }
            return { ...prev, board, currentTurnId: event.current_turn, winner: null, winLine };
          });
          break;
        }
        case "GameWon": {
          const board = event.board.map((c) => c ?? null) as CellValue[];
          const winLine = findWinLine(board);
          appendMoveFromDiff(prevBoardRef.current, board);
          prevBoardRef.current = board;
          setGame((prev) => {
            if (prev.isSpectator) {
              const winnerSymbol = Object.entries(
                {} as Record<string, PlayerSymbol>
              ).length
                ? null
                : null;
              void winnerSymbol;
              setPhase("finished");
              setStatusText("Game over!");
            } else {
              const winnerSymbol = event.winner === prev.myPlayerId
                ? prev.mySymbol
                : (prev.mySymbol === "X" ? "O" : "X");
              setPhase("finished");
              setStatusText(`${winnerSymbol} wins!`);
            }
            return { ...prev, board, currentTurnId: null, winner: prev.isSpectator ? "draw" : (event.winner === prev.myPlayerId ? prev.mySymbol : (prev.mySymbol === "X" ? "O" : "X")), winLine };
          });
          break;
        }
        case "GameDraw": {
          const board = event.board.map((c) => c ?? null) as CellValue[];
          appendMoveFromDiff(prevBoardRef.current, board);
          prevBoardRef.current = board;
          setGame((prev) => ({ ...prev, board, currentTurnId: null, winner: "draw", winLine: null }));
          setPhase("finished");
          setStatusText("Draw!");
          break;
        }
      }
    },
    [appendMoveFromDiff, isSpectator]
  );

  useEffect(() => {
    if (!auth || !gameCode) return;

    wsRef.current?.close();
    const ws = new WebSocket(`${WS_URL}?token=${encodeURIComponent(auth.token)}`);
    wsRef.current = ws;

    ws.onopen = () => {
      if (isSpectator) {
        ws.send(JSON.stringify({ SpectateGame: gameCode }));
        setStatusText("Joining as spectator…");
      } else {
        ws.send(JSON.stringify({ JoinGame: gameCode }));
        setStatusText("Waiting for opponent…");
      }
    };
    ws.onmessage = (e) => handleIncomingMessage(e.data);
    ws.onclose = () => setStatusText("Disconnected from server");

    return () => {
      if (!isSpectator && ws.readyState === WebSocket.OPEN) {
        ws.send(JSON.stringify({ LeaveGame: gameCode }));
      }
      ws.close();
    };
  }, [auth, gameCode, isSpectator, handleIncomingMessage]);

  const sendMove = useCallback((position: number) => {
    if (!wsRef.current || wsRef.current.readyState !== WebSocket.OPEN) return;
    wsRef.current.send(JSON.stringify({
      Message: { game_code: gameCode, message: { MakeMove: String(position) } },
    }));
  }, [gameCode]);

  const handleCellClick = (index: number) => {
    if (phase !== "playing" || isSpectator) return;
    if (game.board[index] !== null || game.winner) return;
    if (game.currentTurnId !== game.myPlayerId) return;
    sendMove(index);
  };

  const handleCopyCode = async () => {
    try {
      await navigator.clipboard.writeText(gameCode);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch { /* clipboard may not be available */ }
  };

  const handleLeave = () => {
    router.push("/lobby");
  };

  const isMyTurn = !isSpectator && phase === "playing" && game.currentTurnId === game.myPlayerId;

  if (isLoading || !auth) return null;

  const activeTurnSymbol: PlayerSymbol | null = game.currentTurnId
    ? (game.currentTurnId === game.myPlayerId ? game.mySymbol : (game.mySymbol === "X" ? "O" : "X"))
    : null;

  // Waiting screen with game code
  if (phase === "waiting" && !isSpectator) {
    return (
      <div className="flex flex-col flex-1 bg-background">
        <Nav />
        <div className="flex flex-1 items-center justify-center p-4">
          <Card className="w-full max-w-sm">
            <CardContent className="flex flex-col items-center gap-6 pt-2">
              <div className="flex items-center gap-3">
                <XIcon className="size-8 text-x-color opacity-40 animate-pulse" />
                <OIcon className="size-8 text-o-color opacity-40 animate-pulse" />
              </div>

              <div className="flex flex-col items-center gap-2">
                <p className="text-sm text-muted-foreground font-medium">Waiting for opponent…</p>
                <p className="text-xs text-muted-foreground/60">Share this code with your opponent</p>
              </div>

              <div className="flex flex-col items-center gap-3 w-full">
                <div className="flex items-center gap-2 px-6 py-4 rounded-lg bg-surface-raised border border-border w-full justify-center">
                  <span className="text-3xl font-mono font-bold tracking-[0.3em] text-foreground select-all">
                    {gameCode}
                  </span>
                </div>
                <Button
                  variant="outline"
                  size="sm"
                  onClick={handleCopyCode}
                  className="gap-1.5"
                >
                  {copied ? <Check className="size-3.5" /> : <Copy className="size-3.5" />}
                  {copied ? "Copied!" : "Copy Code"}
                </Button>
              </div>

              <Button variant="ghost" size="sm" onClick={handleLeave} className="text-muted-foreground">
                Cancel
              </Button>
            </CardContent>
          </Card>
        </div>
      </div>
    );
  }

  // Game board (playing, finished, or spectating)
  return (
    <div className="flex flex-col flex-1 bg-background">
      <header className="flex items-center justify-between px-5 h-12 border-b border-border bg-surface shrink-0">
        <div className="flex items-center gap-3">
          <button
            onClick={handleLeave}
            className="flex items-center gap-1.5 hover:opacity-80 transition-opacity"
          >
            <div className="size-5 rounded bg-primary flex items-center justify-center">
              <span className="text-[10px] font-bold text-primary-foreground tracking-tight">#</span>
            </div>
            <span className="text-sm font-semibold tracking-tight text-foreground">tac</span>
          </button>
          <div className="h-4 w-px bg-border" />
          <span className="text-xs font-mono text-muted-foreground">{gameCode}</span>
          {isSpectator && (
            <Badge variant="secondary" className="gap-1">
              <Eye className="size-3" />
              Spectating
            </Badge>
          )}
        </div>
        <Button variant="ghost" size="sm" onClick={handleLeave} className="text-muted-foreground hover:text-destructive">
          Leave
        </Button>
      </header>

      <div className="flex flex-1 overflow-hidden">
        <aside className="hidden lg:flex flex-col w-52 border-r border-border bg-surface shrink-0">
          <div className="px-4 py-3 border-b border-border">
            <span className="text-xs font-semibold text-muted-foreground uppercase tracking-wider">Moves</span>
          </div>
          <div className="flex-1 overflow-y-auto p-3">
            {moveHistory.length === 0 ? (
              <p className="text-xs text-muted-foreground/50 italic">No moves yet</p>
            ) : (
              <div className="flex flex-col gap-0.5">
                {moveHistory.map((m, i) => (
                  <div key={i} className="flex items-center gap-2 px-2 py-1 rounded text-xs font-mono">
                    <span className="text-muted-foreground/50 w-4 text-right">{i + 1}.</span>
                    <span className="text-foreground">{m}</span>
                  </div>
                ))}
              </div>
            )}
          </div>
        </aside>

        <div className="flex flex-1 flex-col items-center justify-center gap-6 p-6">
          <div className="flex items-center gap-4">
            <PlayerTag
              symbol="X"
              isActive={activeTurnSymbol === "X" && phase === "playing"}
              isMe={!isSpectator && game.mySymbol === "X"}
              isWinner={game.winner === "X"}
            />
            <div className="text-xs font-mono text-muted-foreground/40 select-none">vs</div>
            <PlayerTag
              symbol="O"
              isActive={activeTurnSymbol === "O" && phase === "playing"}
              isMe={!isSpectator && game.mySymbol === "O"}
              isWinner={game.winner === "O"}
            />
          </div>

          <div className="relative">
            <div
              className="grid grid-cols-3 gap-[3px] rounded-lg overflow-hidden bg-board-line p-[3px]"
              style={{ width: "min(72vw, 340px)", height: "min(72vw, 340px)" }}
            >
              {game.board.map((cell, i) => {
                const isWinCell = game.winLine?.includes(i) ?? false;
                const isEmpty = cell === null;
                const canClick = isEmpty && isMyTurn && !game.winner;

                return (
                  <button
                    key={i}
                    onClick={() => handleCellClick(i)}
                    disabled={!canClick}
                    className={`
                      flex items-center justify-center bg-board transition-all duration-150
                      ${canClick ? "hover:bg-cell-hover cursor-pointer" : "cursor-default"}
                      ${isWinCell ? "bg-win-glow/10" : ""}
                    `}
                  >
                    {cell === "X" && (
                      <XIcon className={`size-[45%] text-x-color transition-all duration-200 ${isWinCell ? "scale-110 drop-shadow-[0_0_12px_var(--x-color)]" : ""}`} />
                    )}
                    {cell === "O" && (
                      <OIcon className={`size-[45%] text-o-color transition-all duration-200 ${isWinCell ? "scale-110 drop-shadow-[0_0_12px_var(--o-color)]" : ""}`} />
                    )}
                  </button>
                );
              })}
            </div>
          </div>

          <div className="flex flex-col items-center gap-3">
            <p className="text-sm font-medium text-foreground/80">{statusText}</p>
            {phase === "finished" && !isSpectator && (
              <Button onClick={handleLeave}>
                Back to Lobby
              </Button>
            )}
            {phase === "finished" && isSpectator && (
              <Button variant="outline" onClick={handleLeave}>
                Leave
              </Button>
            )}
          </div>
        </div>

        <aside className="hidden xl:flex flex-col w-52 border-l border-border bg-surface shrink-0">
          <div className="px-4 py-3 border-b border-border">
            <span className="text-xs font-semibold text-muted-foreground uppercase tracking-wider">Info</span>
          </div>
          <div className="flex-1 p-4 flex flex-col gap-4">
            {isSpectator ? (
              <div className="flex flex-col gap-1">
                <span className="text-xs text-muted-foreground">Mode</span>
                <div className="flex items-center gap-2">
                  <Eye className="size-4 text-muted-foreground" />
                  <span className="text-sm font-semibold text-foreground">Spectator</span>
                </div>
              </div>
            ) : game.mySymbol ? (
              <div className="flex flex-col gap-1">
                <span className="text-xs text-muted-foreground">You are</span>
                <div className="flex items-center gap-2">
                  {game.mySymbol === "X"
                    ? <XIcon className="size-5 text-x-color" />
                    : <OIcon className="size-5 text-o-color" />}
                  <span className="text-sm font-semibold text-foreground">{game.mySymbol}</span>
                </div>
              </div>
            ) : null}
            <div className="flex flex-col gap-1">
              <span className="text-xs text-muted-foreground">Turn</span>
              <span className="text-sm text-foreground font-medium">
                {phase === "finished"
                  ? (game.winner === "draw" ? "Draw" : `${game.winner} wins`)
                  : isSpectator
                    ? "Watching…"
                    : isMyTurn ? "Your turn" : "Opponent's turn"}
              </span>
            </div>
            {moveHistory.length > 0 && (
              <div className="flex flex-col gap-1">
                <span className="text-xs text-muted-foreground">Moves</span>
                <span className="text-sm text-foreground font-medium">{moveHistory.length}</span>
              </div>
            )}
          </div>
        </aside>
      </div>
    </div>
  );
}

function PlayerTag({
  symbol,
  isActive,
  isMe,
  isWinner,
}: {
  symbol: "X" | "O";
  isActive: boolean;
  isMe: boolean;
  isWinner: boolean;
}) {
  const color = symbol === "X" ? "text-x-color" : "text-o-color";
  const Icon = symbol === "X" ? XIcon : OIcon;

  return (
    <div className={`
      flex items-center gap-2 px-3 py-1.5 rounded-lg border transition-all duration-200
      ${isActive ? "border-primary/50 bg-primary/5" : "border-transparent bg-surface-raised"}
      ${isWinner ? "ring-2 ring-win-glow/40" : ""}
    `}>
      <Icon className={`size-4 ${color}`} />
      <span className={`text-sm font-semibold ${color}`}>{symbol}</span>
      {isMe && (
        <Badge variant="secondary" className="text-[10px] px-1.5 py-0">
          you
        </Badge>
      )}
    </div>
  );
}

export default function PlayPage() {
  return (
    <Suspense>
      <PlayContent />
    </Suspense>
  );
}
