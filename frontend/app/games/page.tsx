"use client";

import { useCallback, useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import { useAuth } from "@/lib/auth-context";
import { API, authHeaders } from "@/lib/types";
import type { GameListItem } from "@/lib/types";
import { Nav } from "@/components/nav";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";

export default function GamesPage() {
  const { auth, isLoading } = useAuth();
  const router = useRouter();
  const [games, setGames] = useState<GameListItem[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    if (!isLoading && !auth) router.replace("/");
  }, [auth, isLoading, router]);

  const fetchGames = useCallback(async () => {
    if (!auth) return;
    setLoading(true);
    try {
      const res = await fetch(`${API}/api/v1/games?status=pending&limit=20`, {
        headers: authHeaders(auth.token),
      });
      if (res.ok) {
        const data = await res.json();
        setGames(data.games ?? []);
      }
    } finally {
      setLoading(false);
    }
  }, [auth]);

  useEffect(() => {
    if (auth) fetchGames();
  }, [auth, fetchGames]);

  const handleJoin = useCallback(async (game: GameListItem) => {
    if (!auth) return;
    const res = await fetch(`${API}/api/v1/join_game`, {
      method: "POST",
      headers: authHeaders(auth.token),
      body: JSON.stringify({ gameCode: game.gameCode }),
    });
    if (!res.ok) {
      const err = await res.json().catch(() => ({}));
      alert(err.message ?? "Failed to join game");
      return;
    }
    const data = await res.json();
    router.push(`/play?gameId=${data.gameId}&gameCode=${data.gameCode}`);
  }, [auth, router]);

  const handleSpectate = useCallback((game: GameListItem) => {
    router.push(`/play?gameCode=${game.gameCode}&spectate=true`);
  }, [router]);

  if (isLoading || !auth) return null;

  return (
    <div className="flex flex-col flex-1 bg-background">
      <Nav />
      <div className="flex flex-1 flex-col overflow-hidden">
        <div className="flex items-center justify-between px-5 py-3 border-b border-border shrink-0">
          <div className="flex items-center gap-3">
            <Button variant="ghost" size="sm" onClick={() => router.push("/lobby")}>
              &larr; Back
            </Button>
            <h2 className="text-sm font-semibold text-foreground">Browse Games</h2>
          </div>
          <Button variant="ghost" size="sm" onClick={fetchGames} disabled={loading}>
            {loading ? "Loading…" : "Refresh"}
          </Button>
        </div>

        <div className="flex-1 overflow-y-auto p-4">
          {loading && games.length === 0 ? (
            <div className="flex items-center justify-center h-32">
              <p className="text-sm text-muted-foreground">Loading games…</p>
            </div>
          ) : games.length === 0 ? (
            <div className="flex flex-col items-center justify-center h-32 gap-2">
              <p className="text-sm text-muted-foreground">No open games.</p>
              <p className="text-xs text-muted-foreground/60">Create one to get started.</p>
            </div>
          ) : (
            <div className="flex flex-col gap-2 max-w-2xl mx-auto">
              {games.map((g) => (
                <Card key={g.gameId} size="sm">
                  <CardContent className="flex items-center justify-between">
                    <div className="flex flex-col gap-0.5 min-w-0">
                      <span className="text-sm font-medium text-foreground truncate">
                        {g.creatorUsername}&apos;s game
                      </span>
                      <div className="flex items-center gap-2">
                        <span className="text-xs font-mono text-muted-foreground/60">{g.gameCode}</span>
                        <Badge variant="secondary">
                          {g.status === "pending" ? "Waiting" : g.status}
                        </Badge>
                      </div>
                    </div>
                    <div className="flex gap-2 shrink-0">
                      {g.status === "in_progress" && (
                        <Button size="sm" variant="outline" onClick={() => handleSpectate(g)}>
                          Spectate
                        </Button>
                      )}
                      {g.status === "pending" && (
                        <Button size="sm" onClick={() => handleJoin(g)}>
                          Join
                        </Button>
                      )}
                    </div>
                  </CardContent>
                </Card>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
