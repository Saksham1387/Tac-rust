"use client";

import { useCallback, useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import { useAuth } from "@/lib/auth-context";
import { API, authHeaders } from "@/lib/types";
import { XIcon, OIcon } from "@/components/icons";
import { Nav } from "@/components/nav";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Card, CardContent } from "@/components/ui/card";
import { Separator } from "@/components/ui/separator";

export default function LobbyPage() {
  const { auth, isLoading } = useAuth();
  const router = useRouter();
  const [code, setCode] = useState("");
  const [creating, setCreating] = useState(false);

  useEffect(() => {
    if (!isLoading && !auth) router.replace("/");
  }, [auth, isLoading, router]);

  const handleCreateGame = useCallback(async () => {
    if (!auth) return;
    setCreating(true);
    try {
      const res = await fetch(`${API}/api/v1/create_game`, {
        method: "POST",
        headers: authHeaders(auth.token),
        body: JSON.stringify({}),
      });
      if (!res.ok) {
        alert("Failed to create game");
        return;
      }
      const data = await res.json();
      router.push(`/play?gameId=${data.gameId}&gameCode=${data.gameCode}`);
    } finally {
      setCreating(false);
    }
  }, [auth, router]);

  const handleJoinByCode = useCallback(async (gameCode: string) => {
    if (!auth || !gameCode.trim()) return;
    const res = await fetch(`${API}/api/v1/join_game`, {
      method: "POST",
      headers: authHeaders(auth.token),
      body: JSON.stringify({ gameCode: gameCode.toUpperCase() }),
    });
    if (!res.ok) {
      const err = await res.json().catch(() => ({}));
      alert(err.message ?? "Game not found or not available");
      return;
    }
    const data = await res.json();
    router.push(`/play?gameId=${data.gameId}&gameCode=${data.gameCode}`);
  }, [auth, router]);

  if (isLoading || !auth) return null;

  return (
    <div className="flex flex-col flex-1 bg-background">
      <Nav />
      <div className="flex flex-1 items-center justify-center p-4">
        <Card className="w-full max-w-sm">
          <CardContent className="flex flex-col items-center gap-6">
            <div className="flex flex-col items-center gap-2 pt-2">
              <div className="flex items-center gap-3 mb-1">
                <XIcon className="size-8 text-x-color opacity-60" />
                <OIcon className="size-8 text-o-color opacity-60" />
              </div>
              <h1 className="text-2xl font-bold tracking-tight text-foreground">
                Hey, {auth.username}
              </h1>
              <p className="text-sm text-muted-foreground text-center">
                Create or join a game to start playing.
              </p>
            </div>

            <div className="flex flex-col gap-2 w-full">
              <Button onClick={handleCreateGame} disabled={creating} className="w-full">
                {creating ? "Creating…" : "Create Game"}
              </Button>
              <Button variant="outline" className="w-full" onClick={() => router.push("/games")}>
                Browse Games
              </Button>
            </div>

            <div className="flex items-center gap-3 w-full">
              <Separator className="flex-1" />
              <span className="text-xs text-muted-foreground">or join by code</span>
              <Separator className="flex-1" />
            </div>

            <div className="flex gap-2 w-full">
              <Input
                value={code}
                onChange={(e) => setCode(e.target.value.toUpperCase())}
                onKeyDown={(e) => e.key === "Enter" && code.trim() && handleJoinByCode(code.trim())}
                placeholder="GAME CODE"
                maxLength={6}
                className="font-mono tracking-widest"
              />
              <Button
                variant="outline"
                onClick={() => code.trim() && handleJoinByCode(code.trim())}
                disabled={!code.trim()}
              >
                Join
              </Button>
            </div>
          </CardContent>
        </Card>
      </div>
    </div>
  );
}
