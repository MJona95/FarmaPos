import { NavLink, Outlet, useLocation, useNavigate } from "react-router-dom";
import {
  BarChart3,
  Calendar,
  FlaskConical,
  LogOut,
  Moon,
  Package,
  Settings,
  ShoppingCart,
  Sun,
  Truck,
  Users,
  Wallet,
} from "lucide-react";
import { useAuth } from "../../context/AuthContext";
import { useSyncStatus } from "../../hooks/useSyncStatus";
import { useTheme } from "../../hooks/useTheme";
import { Badge } from "../ui";

const NAV_ITEMS = [
  { to: "/pos", label: "Punto de venta", icon: ShoppingCart, admin: false },
  { to: "/inventario", label: "Inventario", icon: Package, admin: false },
  { to: "/farmacos", label: "Fármacos", icon: FlaskConical, admin: true },
  { to: "/compras", label: "Compras", icon: Truck, admin: false },
  { to: "/vencimientos", label: "Vencimientos", icon: Calendar, admin: false },
  { to: "/caja", label: "Caja", icon: Wallet, admin: false },
  { to: "/reportes", label: "Reportes", icon: BarChart3, admin: true },
  { to: "/config", label: "Configuración", icon: Settings, admin: true },
  { to: "/usuarios", label: "Usuarios", icon: Users, admin: true },
];

export function AppShell() {
  const { user, isAdmin, logout } = useAuth();
  const { theme, toggleTheme } = useTheme();
  const { status } = useSyncStatus();
  const location = useLocation();
  const navigate = useNavigate();

  const items = NAV_ITEMS.filter((item) => !item.admin || isAdmin);
  const current =
    items.find((item) => location.pathname.startsWith(item.to)) ??
    NAV_ITEMS.find((item) => location.pathname.startsWith(item.to));

  const handleLogout = async () => {
    await logout();
    navigate("/login", { replace: true });
  };

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand">
          <span className="brand-mark">
            <ShoppingCart size={18} />
          </span>
          <span>Farmacia POS</span>
        </div>

        <nav className="nav">
          {items.map(({ to, label, icon: Icon }) => (
            <NavLink
              key={to}
              to={to}
              className={({ isActive }) =>
                `nav-item${isActive ? " active" : ""}`
              }
            >
              <Icon size={18} />
              <span>{label}</span>
            </NavLink>
          ))}
        </nav>

        <div className="nav-spacer" />

        <button className="nav-item" onClick={handleLogout}>
          <LogOut size={18} />
          <span>Cerrar sesión</span>
        </button>
      </aside>

      <div className="main">
        <header className="topbar">
          <div>
            <div className="topbar-title">{current?.label ?? "Farmacia"}</div>
            <div className="topbar-subtitle">
              {user ? `${user.nombre} · ${user.rol}` : "Sesión no iniciada"}
            </div>
          </div>

          <div className="topbar-spacer" />

          {status ? (
            status.error > 0 ? (
              <Badge tone="danger">{status.error} con error</Badge>
            ) : status.pending > 0 ? (
              <Badge tone="warning">{status.pending} por sincronizar</Badge>
            ) : (
              <Badge tone="success">Sincronizado</Badge>
            )
          ) : null}

          <button
            className="icon-btn"
            onClick={toggleTheme}
            title="Cambiar tema"
          >
            {theme === "dark" ? <Sun size={18} /> : <Moon size={18} />}
          </button>
        </header>

        <main className="content">
          <Outlet />
        </main>
      </div>
    </div>
  );
}
