"use client";

import { useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import { useAuth } from "@/lib/auth-context";
import { API, GOOGLE_CLIENT_ID, buildGoogleOAuthUrl } from "@/lib/types";
import { XIcon, OIcon } from "@/components/icons";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Separator } from "@/components/ui/separator";
import { Card, CardContent, CardHeader, CardTitle, CardDescription } from "@/components/ui/card";

export default function AuthPage() {
  const { auth, isLoading, signIn } = useAuth();
  const router = useRouter();
  const [mode, setMode] = useState<"signin" | "signup">("signin");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");

  useEffect(() => {
    if (!isLoading && auth) router.replace("/lobby");
  }, [auth, isLoading, router]);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!username.trim() || !password) return;
    setLoading(true);
    setError("");

    try {
      if (mode === "signup") {
        const signupRes = await fetch(`${API}/signup`, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ username: username.trim(), password }),
        });
        if (!signupRes.ok) {
          setError("Username already taken or invalid");
          return;
        }
      }

      const signinRes = await fetch(`${API}/signin`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ username: username.trim(), password }),
      });

      if (!signinRes.ok) {
        setError("Invalid credentials");
        return;
      }

      const data = await signinRes.json();
      signIn({ token: data.token, userId: data.user_id, username: data.username });
      router.push("/lobby");
    } catch {
      setError("Connection error — is the backend running?");
    } finally {
      setLoading(false);
    }
  };

  const handleGoogleSignIn = () => {
    if (!GOOGLE_CLIENT_ID) {
      setError("Google sign-in is not configured");
      return;
    }

    window.location.href = buildGoogleOAuthUrl();
  };

  if (isLoading) return null;
  if (auth) return null;

  return (
    <div className="flex flex-col flex-1 bg-background">
      <header className="flex items-center px-5 h-12 border-b border-border bg-surface shrink-0">
        <div className="flex items-center gap-1.5">
          <div className="size-5 rounded bg-primary flex items-center justify-center">
            <span className="text-[10px] font-bold text-primary-foreground tracking-tight">#</span>
          </div>
          <span className="text-sm font-semibold tracking-tight text-foreground">tac</span>
        </div>
      </header>

      <div className="flex flex-1 items-center justify-center p-4">
        <Card className="w-full max-w-sm">
          <CardHeader className="items-center text-center">
            <div className="flex items-center gap-3 mb-2">
              <XIcon className="size-8 text-x-color opacity-60" />
              <OIcon className="size-8 text-o-color opacity-60" />
            </div>
            <CardTitle className="text-2xl font-bold tracking-tight">
              {mode === "signin" ? "Welcome back" : "Create account"}
            </CardTitle>
            <CardDescription>
              {mode === "signin"
                ? "Sign in to play tic-tac-toe online."
                : "Sign up to start playing."}
            </CardDescription>
          </CardHeader>
          <CardContent>
            <form onSubmit={handleSubmit} className="flex flex-col gap-3">
              <Input
                type="text"
                value={username}
                onChange={(e) => setUsername(e.target.value)}
                placeholder="Username"
                autoComplete="username"
              />
              <Input
                type="password"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                placeholder="Password"
                autoComplete={mode === "signup" ? "new-password" : "current-password"}
              />
              {error && (
                <p className="text-xs text-destructive font-medium">{error}</p>
              )}
              <Button
                type="submit"
                disabled={loading || !username.trim() || !password}
                className="w-full"
              >
                {loading ? "…" : mode === "signin" ? "Sign In" : "Create Account"}
              </Button>
            </form>

            <div className="my-4 flex items-center gap-3">
              <Separator className="flex-1" />
              <span className="text-[11px] font-medium text-muted-foreground">or</span>
              <Separator className="flex-1" />
            </div>

            <Button
              type="button"
              variant="outline"
              className="w-full"
              onClick={handleGoogleSignIn}
            >
              <span className="font-semibold">G</span>
              Continue with Google
            </Button>

            <div className="mt-5 text-center">
              <button
                onClick={() => { setMode(mode === "signin" ? "signup" : "signin"); setError(""); }}
                className="text-xs text-muted-foreground hover:text-foreground transition-colors"
              >
                {mode === "signin"
                  ? "Don't have an account? Sign up"
                  : "Already have an account? Sign in"}
              </button>
            </div>
          </CardContent>
        </Card>
      </div>
    </div>
  );
}
