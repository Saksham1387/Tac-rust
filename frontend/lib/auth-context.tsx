"use client";

import { createContext, useCallback, useContext, useEffect, useState } from "react";
import type { AuthState } from "./types";
import { clearAuth, loadAuth, saveAuth } from "./types";

interface AuthContextValue {
  auth: AuthState | null;
  isLoading: boolean;
  signIn: (data: AuthState) => void;
  signOut: () => void;
}

const AuthContext = createContext<AuthContextValue | null>(null);

export function AuthProvider({ children }: { children: React.ReactNode }) {
  const [auth, setAuth] = useState<AuthState | null>(null);
  const [isLoading, setIsLoading] = useState(true);

  useEffect(() => {
    const stored = loadAuth();
    if (stored) setAuth(stored);
    setIsLoading(false);
  }, []);

  const signIn = useCallback((data: AuthState) => {
    saveAuth(data);
    setAuth(data);
  }, []);

  const signOut = useCallback(() => {
    clearAuth();
    setAuth(null);
  }, []);

  return (
    <AuthContext.Provider value={{ auth, isLoading, signIn, signOut }}>
      {children}
    </AuthContext.Provider>
  );
}

export function useAuth() {
  const ctx = useContext(AuthContext);
  if (!ctx) throw new Error("useAuth must be used within AuthProvider");
  return ctx;
}
