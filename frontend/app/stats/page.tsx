"use client";

import { useCallback, useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import { useAuth } from "@/lib/auth-context";
import { API, authHeaders } from "@/lib/types";
import type { UserStats } from "@/lib/types";
import { Nav } from "@/components/nav";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";

export default function StatsPage() {
  const { auth, isLoading } = useAuth();
  const router = useRouter();
  const [stats, setStats] = useState<UserStats | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    if (!isLoading && !auth) router.replace("/");
  }, [auth, isLoading, router]);

  const fetchStats = useCallback(async () => {
    if (!auth) return;
    setLoading(true);
    try {
      const res = await fetch(`${API}/api/v1/user/stats`, {
        headers: authHeaders(auth.token),
      });
      if (res.ok) {
        const data = await res.json();
        setStats(data);
      }
    } finally {
      setLoading(false);
    }
  }, [auth]);

  useEffect(() => {
    if (auth) fetchStats();
  }, [auth, fetchStats]);

  if (isLoading || !auth) return null;

  return (
    <div className="flex flex-col flex-1 bg-background">
      <Nav />
      <div className="flex flex-1 flex-col overflow-hidden">
        <div className="flex items-center gap-3 px-5 py-3 border-b border-border shrink-0">
          <Button variant="ghost" size="sm" onClick={() => router.push("/lobby")}>
            &larr; Back
          </Button>
          <h2 className="text-sm font-semibold text-foreground">Your Stats</h2>
        </div>

        <div className="flex-1 overflow-y-auto p-6">
          {loading ? (
            <div className="flex items-center justify-center h-32">
              <p className="text-sm text-muted-foreground">Loading…</p>
            </div>
          ) : !stats ? (
            <div className="flex items-center justify-center h-32">
              <p className="text-sm text-muted-foreground">No stats available.</p>
            </div>
          ) : (
            <div className="max-w-lg mx-auto flex flex-col gap-6">
              <div className="flex flex-col gap-1">
                <p className="text-2xl font-bold text-foreground">{stats.username}</p>
                <p className="text-sm text-muted-foreground">{stats.gamesPlayed} games played</p>
              </div>

              <div className="grid grid-cols-3 gap-3">
                <StatCard label="Wins" value={stats.wins} color="text-emerald-400" />
                <StatCard label="Losses" value={stats.losses} color="text-destructive" />
                <StatCard label="Draws" value={stats.draws} color="text-muted-foreground" />
              </div>

              <div className="grid grid-cols-2 gap-3">
                <StatCard label="Win Rate" value={`${Math.round((stats.winRate ?? 0) * 100)}%`} />
                <StatCard label="Current Streak" value={stats.currentStreak} />
                <StatCard label="Best Streak" value={stats.longestStreak} />
              </div>

              <div className="flex flex-col gap-2">
                <div className="flex justify-between text-xs text-muted-foreground">
                  <span>Win Rate</span>
                  <span>{Math.round((stats.winRate ?? 0) * 100)}%</span>
                </div>
                <div className="h-2 bg-surface-raised rounded-full overflow-hidden">
                  <div
                    className="h-full bg-primary rounded-full transition-all"
                    style={{ width: `${(stats.winRate ?? 0) * 100}%` }}
                  />
                </div>
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

function StatCard({
  label,
  value,
  color,
}: {
  label: string;
  value: string | number;
  color?: string;
}) {
  return (
    <Card size="sm">
      <CardContent className="flex flex-col gap-1">
        <span className={`text-2xl font-bold ${color ?? "text-foreground"}`}>{value}</span>
        <span className="text-xs text-muted-foreground">{label}</span>
      </CardContent>
    </Card>
  );
}
