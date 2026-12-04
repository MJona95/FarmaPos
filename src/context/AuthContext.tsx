import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
} from "react";
import type { ReactNode } from "react";
import * as usuariosService from "../services/usuarios";
import type { Rol, Usuario } from "../types/usuario";

interface AuthContextValue {
  user: Usuario | null;
  loading: boolean;
  isAdmin: boolean;
  login: (usuario: string, password: string) => Promise<void>;
  logout: () => Promise<void>;
  can: (role: Rol) => boolean;
}

const AuthContext = createContext<AuthContextValue | null>(null);

export function AuthProvider({ children }: { children: ReactNode }) {
  const [user, setUser] = useState<Usuario | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    usuariosService
      .getCurrentUser()
      .then((current) => setUser(current))
      .catch(() => setUser(null))
      .finally(() => setLoading(false));
  }, []);

  const login = useCallback(async (usuario: string, password: string) => {
    const current = await usuariosService.login(usuario, password);
    setUser(current);
  }, []);

  const logout = useCallback(async () => {
    try {
      await usuariosService.logout();
    } finally {
      setUser(null);
    }
  }, []);

  const value = useMemo<AuthContextValue>(
    () => ({
      user,
      loading,
      isAdmin: user?.rol === "admin",
      login,
      logout,
      can: (role) => user?.rol === role,
    }),
    [user, loading, login, logout],
  );

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
}

export function useAuth(): AuthContextValue {
  const ctx = useContext(AuthContext);
  if (!ctx) {
    throw new Error("useAuth debe usarse dentro de AuthProvider");
  }
  return ctx;
}
