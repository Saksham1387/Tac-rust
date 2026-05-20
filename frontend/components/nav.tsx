"use client";

import Link from "next/link";
import { usePathname, useRouter } from "next/navigation";
import { useAuth } from "@/lib/auth-context";
import { Button } from "@/components/ui/button";

export function Nav() {
  const { auth, signOut } = useAuth();
  const pathname = usePathname();
  const router = useRouter();
  const inGame = pathname.startsWith("/play");

  if (!auth) return null;

  return (
    <header className="flex items-center justify-between px-5 h-12 border-b border-border bg-surface shrink-0">
      <div className="flex items-center gap-3">
        <Link href="/lobby" className="flex items-center gap-1.5 hover:opacity-80 transition-opacity">
          <div className="size-5 rounded bg-primary flex items-center justify-center">
            <span className="text-[10px] font-bold text-primary-foreground tracking-tight">#</span>
          </div>
          <span className="text-sm font-semibold tracking-tight text-foreground">tac</span>
        </Link>
      </div>
      <div className="flex items-center gap-2">
        {!inGame && (
          <>
            <Button
              variant={pathname === "/stats" ? "secondary" : "ghost"}
              size="sm"
              asChild
            >
              <Link href="/stats">Stats</Link>
            </Button>
            <Button
              variant={pathname === "/history" ? "secondary" : "ghost"}
              size="sm"
              asChild
            >
              <Link href="/history">History</Link>
            </Button>
          </>
        )}
        <span className="text-xs text-muted-foreground font-mono hidden sm:inline ml-2">{auth.username}</span>
        {inGame ? (
          <Button
            variant="ghost"
            size="sm"
            onClick={() => router.push("/lobby")}
            className="text-muted-foreground hover:text-destructive"
          >
            Leave
          </Button>
        ) : (
          <Button
            variant="ghost"
            size="sm"
            onClick={() => { signOut(); router.push("/"); }}
            className="text-muted-foreground hover:text-destructive"
          >
            Sign out
          </Button>
        )}
      </div>
    </header>
  );
}
