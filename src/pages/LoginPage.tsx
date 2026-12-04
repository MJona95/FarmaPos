import { useState } from "react";
import type { FormEvent } from "react";
import { Navigate, useNavigate } from "react-router-dom";
import { Store } from "lucide-react";
import { useAuth } from "../context/AuthContext";
import { Button, Input, useToast } from "../components/ui";
import { toMessage } from "../lib/errors";

export function LoginPage() {
  const { user, loading: authLoading, login } = useAuth();
  const navigate = useNavigate();
  const { notify } = useToast();

  const [usuario, setUsuario] = useState("");
  const [password, setPassword] = useState("");
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(false);

  if (authLoading) {
    return <div className="empty">Cargando…</div>;
  }

  if (user) {
    return <Navigate to="/pos" replace />;
  }

  const handleSubmit = async (event: FormEvent) => {
    event.preventDefault();
    setError("");
    setLoading(true);
    try {
      await login(usuario.trim(), password);
      notify("Bienvenido", "success");
      navigate("/pos", { replace: true });
    } catch (err) {
      setError(toMessage(err));
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="login-page">
      <form className="login-card" onSubmit={handleSubmit}>
        <div className="login-brand">
          <span className="login-logo">
            <Store size={22} />
          </span>
          <div>
            <h1 className="page-title">Farmacia POS</h1>
            <p className="page-subtitle">Inicia sesión para continuar</p>
          </div>
        </div>

        <div className="grid" style={{ gap: 14 }}>
          <Input
            label="Usuario"
            name="usuario"
            value={usuario}
            onChange={(event) => setUsuario(event.target.value)}
            autoFocus
            autoComplete="username"
          />
          <Input
            label="Contraseña"
            name="password"
            type="password"
            value={password}
            onChange={(event) => setPassword(event.target.value)}
            autoComplete="current-password"
            error={error}
          />
          <Button type="submit" loading={loading} className="btn-block">
            Entrar
          </Button>
        </div>

        <p className="hint" style={{ marginTop: 18, textAlign: "center" }}>
          Usuario inicial: <strong>admin</strong> / <strong>admin</strong>
        </p>
      </form>
    </div>
  );
}
