"use client";

import { Suspense, useEffect } from "react";
import { useRouter, useSearchParams } from "next/navigation";
import { useAuth } from "@/lib/auth-context";

function GoogleOAuthCallback() {
  const router = useRouter();
  const searchParams = useSearchParams();
  const { signIn } = useAuth();

  useEffect(() => {
    const token = searchParams.get("token");
    const userId = searchParams.get("user_id");
    const username = searchParams.get("username");

    if (!token || !userId || !username) {
      router.replace("/?error=google_oauth_failed");
      return;
    }

    signIn({ token, userId, username });
    router.replace("/lobby");
  }, [router, searchParams, signIn]);

  return (
    <div className="flex flex-1 items-center justify-center bg-background">
      <p className="text-sm text-muted-foreground">Signing you in...</p>
    </div>
  );
}

export default function GoogleOAuthCallbackPage() {
  return (
    <Suspense
      fallback={
        <div className="flex flex-1 items-center justify-center bg-background">
          <p className="text-sm text-muted-foreground">Signing you in...</p>
        </div>
      }
    >
      <GoogleOAuthCallback />
    </Suspense>
  );
}
