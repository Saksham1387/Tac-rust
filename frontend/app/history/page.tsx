"use client";

import { useCallback, useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import { useAuth } from "@/lib/auth-context";
import { API, authHeaders } from "@/lib/types";
import type { GameHistoryItem } from "@/lib/types";
import { Nav } from "@/components/nav";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";

export default function HistoryPage() {
  const { auth, isLoading } = useAuth();
  const router = useRouter();
  const [items, setItems] = useState<GameHistoryItem[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    if (!isLoading && !auth) router.replace("/");
  }, [auth, isLoading, router]);

  const fetchHistory = useCallback(async () => {
    if (!auth) return;
    setLoading(true);
    try {
      const res = await fetch(`${API}/api/v1/get_game_history?limit=20`, {
        headers: authHeaders(auth.token),
      });
      if (res.ok) {
        const data = await res.json();
        setItems(data.games ?? []);
      }
    } finally {
      setLoading(false);
    }
  }, [auth]);

  useEffect(() => {
    if (auth) fetchHistory();
  }, [auth, fetchHistory]);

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
            <h2 className="text-sm font-semibold text-foreground">Game History</h2>
          </div>
        </div>

        <div className="flex-1 overflow-y-auto p-4">
          {loading ? (
            <div className="flex items-center justify-center h-32">
              <p className="text-sm text-muted-foreground">Loading…</p>
            </div>
          ) : items.length === 0 ? (
            <div className="flex flex-col items-center justify-center h-32 gap-2">
              <p className="text-sm text-muted-foreground">No games yet.</p>
              <p className="text-xs text-muted-foreground/60">Play some games to see your history.</p>
            </div>
          ) : (
            <div className="flex flex-col gap-2 max-w-2xl mx-auto">
              {items.map((item) => (
                <Card key={item.gameId} size="sm">
                  <CardContent className="flex items-center justify-between">
                    <div className="flex flex-col gap-0.5">
                      <span className="text-sm font-medium text-foreground">
                        vs {item.opponentUsername || "Unknown"}
                      </span>
                      <div className="flex items-center gap-2">
                        <span className="text-xs font-mono text-muted-foreground/60">
                          {item.gameCode || "—"}
                        </span>
                        {item.moves > 0 && (
                          <span className="text-xs text-muted-foreground">
                            {item.moves} moves
                          </span>
                        )}
                      </div>
                    </div>
                    <ResultBadge result={item.result} />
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

function ResultBadge({ result }: { result: string }) {
  const r = result?.toLowerCase();
  if (r === "win") return <Badge className="bg-emerald-400/10 text-emerald-400 border-emerald-400/20">Win</Badge>;
  if (r === "loss") return <Badge variant="destructive">Loss</Badge>;
  return <Badge variant="secondary">Draw</Badge>;
}
