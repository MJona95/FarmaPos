import { useCallback, useEffect, useState } from "react";
import { KeyRound, Plus, UserPlus } from "lucide-react";
import {
  Badge,
  Button,
  Card,
  Input,
  Modal,
  Select,
  Table,
  useToast,
} from "../components/ui";
import { dateTime } from "../lib/format";
import { toMessage } from "../lib/errors";
import {
  cambiarPassword,
  crearUsuario,
  listarUsuarios,
} from "../services/usuarios";
import type { Rol, Usuario } from "../types/usuario";

interface FormState {
  nombre: string;
  usuario: string;
  password: string;
  rol: Rol;
}

const EMPTY_FORM: FormState = {
  nombre: "",
  usuario: "",
  password: "",
  rol: "cajero",
};

export function UsuariosPage() {
  const { notify } = useToast();

  const [usuarios, setUsuarios] = useState<Usuario[]>([]);
  const [modalOpen, setModalOpen] = useState(false);
  const [form, setForm] = useState<FormState>(EMPTY_FORM);
  const [saving, setSaving] = useState(false);

  const [passwordUser, setPasswordUser] = useState<Usuario | null>(null);
  const [nuevaPassword, setNuevaPassword] = useState("");
  const [savingPassword, setSavingPassword] = useState(false);

  const cargar = useCallback(async () => {
    setUsuarios(await listarUsuarios());
  }, []);

  useEffect(() => {
    void cargar().catch((err) => notify(toMessage(err), "error"));
  }, [cargar, notify]);

  const abrirNuevo = () => {
    setForm(EMPTY_FORM);
    setModalOpen(true);
  };

  const guardar = async () => {
    if (!form.nombre.trim() || !form.usuario.trim()) {
      notify("Nombre y usuario son obligatorios", "error");
      return;
    }
    if (form.password.length < 4) {
      notify("La contraseña debe tener al menos 4 caracteres", "error");
      return;
    }
    setSaving(true);
    try {
      await crearUsuario({
        nombre: form.nombre.trim(),
        usuario: form.usuario.trim(),
        password: form.password,
        rol: form.rol,
      });
      notify("Usuario creado", "success");
      setModalOpen(false);
      await cargar();
    } catch (err) {
      notify(toMessage(err), "error");
    } finally {
      setSaving(false);
    }
  };

  const abrirPassword = (usuario: Usuario) => {
    setPasswordUser(usuario);
    setNuevaPassword("");
  };

  const guardarPassword = async () => {
    if (!passwordUser) {
      return;
    }
    if (nuevaPassword.length < 4) {
      notify("La contraseña debe tener al menos 4 caracteres", "error");
      return;
    }
    setSavingPassword(true);
    try {
      await cambiarPassword({
        usuarioId: passwordUser.id,
        passwordNueva: nuevaPassword,
      });
      notify("Contraseña actualizada", "success");
      setPasswordUser(null);
    } catch (err) {
      notify(toMessage(err), "error");
    } finally {
      setSavingPassword(false);
    }
  };

  return (
    <div className="grid" style={{ gap: 16 }}>
      <div className="page-header">
        <div>
          <h1 className="page-title">Usuarios</h1>
          <p className="page-subtitle">
            Administra accesos y roles del personal.
          </p>
        </div>
        <Button icon={<Plus size={16} />} onClick={abrirNuevo}>
          Nuevo usuario
        </Button>
      </div>

      <Card title="Usuarios registrados">
        {usuarios.length === 0 ? (
          <div className="empty">No hay usuarios registrados</div>
        ) : (
          <Table>
            <thead>
              <tr>
                <th>Nombre</th>
                <th>Usuario</th>
                <th>Rol</th>
                <th>Estado</th>
                <th>Último acceso</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {usuarios.map((usuario) => (
                <tr key={usuario.id}>
                  <td style={{ fontWeight: 600 }}>{usuario.nombre}</td>
                  <td className="mono">{usuario.usuario}</td>
                  <td>
                    <Badge tone={usuario.rol === "admin" ? "info" : "neutral"}>
                      {usuario.rol}
                    </Badge>
                  </td>
                  <td>
                    <Badge tone={usuario.activo ? "success" : "danger"}>
                      {usuario.activo ? "activo" : "inactivo"}
                    </Badge>
                  </td>
                  <td>{dateTime(usuario.lastLogin)}</td>
                  <td className="num">
                    <Button
                      size="sm"
                      variant="secondary"
                      icon={<KeyRound size={14} />}
                      onClick={() => abrirPassword(usuario)}
                    >
                      Contraseña
                    </Button>
                  </td>
                </tr>
              ))}
            </tbody>
          </Table>
        )}
      </Card>

      <Modal
        open={modalOpen}
        title="Nuevo usuario"
        onClose={() => setModalOpen(false)}
        footer={
          <>
            <Button variant="secondary" onClick={() => setModalOpen(false)}>
              Cancelar
            </Button>
            <Button
              icon={<UserPlus size={16} />}
              loading={saving}
              onClick={() => void guardar()}
            >
              Crear usuario
            </Button>
          </>
        }
      >
        <div className="grid" style={{ gap: 12 }}>
          <Input
            label="Nombre completo"
            value={form.nombre}
            onChange={(event) =>
              setForm({ ...form, nombre: event.target.value })
            }
          />
          <Input
            label="Usuario"
            value={form.usuario}
            onChange={(event) =>
              setForm({ ...form, usuario: event.target.value })
            }
            autoComplete="off"
          />
          <Input
            label="Contraseña"
            type="password"
            value={form.password}
            onChange={(event) =>
              setForm({ ...form, password: event.target.value })
            }
            autoComplete="new-password"
          />
          <Select
            label="Rol"
            value={form.rol}
            onChange={(event) =>
              setForm({ ...form, rol: event.target.value as Rol })
            }
          >
            <option value="cajero">Cajero</option>
            <option value="admin">Administrador</option>
          </Select>
        </div>
      </Modal>

      <Modal
        open={passwordUser !== null}
        title={`Cambiar contraseña${
          passwordUser ? ` · ${passwordUser.nombre}` : ""
        }`}
        onClose={() => setPasswordUser(null)}
        footer={
          <>
            <Button
              variant="secondary"
              onClick={() => setPasswordUser(null)}
            >
              Cancelar
            </Button>
            <Button
              icon={<KeyRound size={16} />}
              loading={savingPassword}
              onClick={() => void guardarPassword()}
            >
              Actualizar
            </Button>
          </>
        }
      >
        <Input
          label="Nueva contraseña"
          type="password"
          value={nuevaPassword}
          onChange={(event) => setNuevaPassword(event.target.value)}
          autoComplete="new-password"
        />
      </Modal>
    </div>
  );
}
