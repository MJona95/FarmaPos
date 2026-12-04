import {
  HashRouter,
  Navigate,
  Outlet,
  Route,
  Routes,
} from "react-router-dom";
import { AppShell } from "./components/layout/AppShell";
import { ToastProvider } from "./components/ui";
import { AuthProvider, useAuth } from "./context/AuthContext";
import { CajaPage } from "./pages/CajaPage";
import { ComprasPage } from "./pages/ComprasPage";
import { ConfigPage } from "./pages/ConfigPage";
import { FarmacosPage } from "./pages/FarmacosPage";
import { InventarioPage } from "./pages/InventarioPage";
import { LoginPage } from "./pages/LoginPage";
import { PosPage } from "./pages/PosPage";
import { ReportesPage } from "./pages/ReportesPage";
import { UsuariosPage } from "./pages/UsuariosPage";
import { VencimientosPage } from "./pages/VencimientosPage";

function RequireAuth() {
  const { user, loading } = useAuth();
  if (loading) {
    return <div className="empty">Cargando…</div>;
  }
  if (!user) {
    return <Navigate to="/login" replace />;
  }
  return <Outlet />;
}

function RequireAdmin() {
  const { isAdmin } = useAuth();
  if (!isAdmin) {
    return <Navigate to="/pos" replace />;
  }
  return <Outlet />;
}

export default function App() {
  return (
    <ToastProvider>
      <AuthProvider>
        <HashRouter>
          <Routes>
            <Route path="/login" element={<LoginPage />} />
            <Route element={<RequireAuth />}>
              <Route element={<AppShell />}>
                <Route index element={<Navigate to="/pos" replace />} />
                <Route path="/pos" element={<PosPage />} />
                <Route path="/inventario" element={<InventarioPage />} />
                <Route path="/compras" element={<ComprasPage />} />
                <Route path="/vencimientos" element={<VencimientosPage />} />
                <Route path="/caja" element={<CajaPage />} />
                <Route element={<RequireAdmin />}>
                  <Route path="/farmacos" element={<FarmacosPage />} />
                  <Route path="/reportes" element={<ReportesPage />} />
                  <Route path="/config" element={<ConfigPage />} />
                  <Route path="/usuarios" element={<UsuariosPage />} />
                </Route>
              </Route>
            </Route>
            <Route path="*" element={<Navigate to="/pos" replace />} />
          </Routes>
        </HashRouter>
      </AuthProvider>
    </ToastProvider>
  );
}
