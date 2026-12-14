import { useCallback, useEffect, useState } from "react";
import { Pencil, Plus, Search } from "lucide-react";
import {
  Badge,
  Button,
  Card,
  Input,
  Modal,
  Table,
  useToast,
} from "../components/ui";
import { toMessage } from "../lib/errors";
import {
  actualizarFarmaco,
  crearFarmaco,
  listarFarmacos,
} from "../services/farmacos";
import type { Farmaco, FarmacoInput } from "../types/farmaco";

interface FormState {
  nombreBase: string;
  concentracionReferencia: string;
  sinonimos: string;
  descripcion: string;
  activo: boolean;
}

const EMPTY_FORM: FormState = {
  nombreBase: "",
  concentracionReferencia: "",
  sinonimos: "",
  descripcion: "",
  activo: true,
};

export function FarmacosPage() {
  const { notify } = useToast();

  const [farmacos, setFarmacos] = useState<Farmaco[]>([]);
  const [busqueda, setBusqueda] = useState("");
  const [loading, setLoading] = useState(false);

  const [modalOpen, setModalOpen] = useState(false);
  const [editing, setEditing] = useState<Farmaco | null>(null);
  const [form, setForm] = useState<FormState>(EMPTY_FORM);
  const [saving, setSaving] = useState(false);

  const cargar = useCallback(async (termino?: string) => {
    setLoading(true);
    try {
      setFarmacos(await listarFarmacos(termino || undefined, false));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void cargar().catch((err) => notify(toMessage(err), "error"));
  }, [cargar, notify]);

  const abrirNuevo = () => {
    setEditing(null);
    setForm(EMPTY_FORM);
    setModalOpen(true);
  };

  const abrirEdicion = (farmaco: Farmaco) => {
    setEditing(farmaco);
    setForm({
      nombreBase: farmaco.nombreBase ?? farmaco.nombre,
      concentracionReferencia: farmaco.concentracionReferencia ?? "",
      sinonimos: farmaco.sinonimos ?? "",
      descripcion: farmaco.descripcion ?? "",
      activo: farmaco.activo,
    });
    setModalOpen(true);
  };

  const guardar = async () => {
    const nombreBase = form.nombreBase.trim();
    if (!nombreBase) {
      notify("El principio activo es obligatorio", "error");
      return;
    }

    const nombre = [nombreBase, form.concentracionReferencia.trim()]
      .filter(Boolean)
      .join(" ");

    const input: FarmacoInput = {
      nombre,
      nombreBase,
      concentracionReferencia: form.concentracionReferencia.trim() || null,
      sinonimos: form.sinonimos.trim() || null,
      descripcion: form.descripcion.trim() || null,
      activo: form.activo,
    };

    setSaving(true);
    try {
      if (editing) {
        await actualizarFarmaco(editing.id, input);
        notify("Fármaco actualizado", "success");
      } else {
        await crearFarmaco(input);
        notify("Fármaco creado", "success");
      }
      setModalOpen(false);
      await cargar(busqueda);
    } catch (err) {
      notify(toMessage(err), "error");
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="grid" style={{ gap: 16 }}>
      <div className="page-header">
        <div>
          <h1 className="page-title">Fármacos</h1>
          <p className="page-subtitle">
            Catálogo de principios activos y sus variantes de concentración.
          </p>
        </div>
        <Button icon={<Plus size={16} />} onClick={abrirNuevo}>
          Nuevo fármaco
        </Button>
      </div>

      <Card
        title="Catálogo de fármacos"
        actions={
          <div className="row">
            <Input
              name="busqueda"
              placeholder="Buscar fármaco o sinónimo"
              value={busqueda}
              onChange={(event) => setBusqueda(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === "Enter") {
                  event.preventDefault();
                  void cargar(busqueda).catch((err) =>
                    notify(toMessage(err), "error"),
                  );
                }
              }}
            />
            <Button
              variant="secondary"
              icon={<Search size={16} />}
              loading={loading}
              onClick={() =>
                void cargar(busqueda).catch((err) =>
                  notify(toMessage(err), "error"),
                )
              }
            >
              Buscar
            </Button>
          </div>
        }
      >
        {farmacos.length === 0 ? (
          <div className="empty">No hay fármacos registrados</div>
        ) : (
          <Table>
            <thead>
              <tr>
                <th>Fármaco</th>
                <th>Principio activo</th>
                <th>Concentración</th>
                <th>Sinónimos</th>
                <th>Estado</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {farmacos.map((farmaco) => (
                <tr key={farmaco.id}>
                  <td style={{ fontWeight: 600 }}>{farmaco.nombre}</td>
                  <td>{farmaco.nombreBase ?? "—"}</td>
                  <td>{farmaco.concentracionReferencia ?? "—"}</td>
                  <td className="muted">{farmaco.sinonimos ?? "—"}</td>
                  <td>
                    <Badge tone={farmaco.activo ? "success" : "neutral"}>
                      {farmaco.activo ? "activo" : "inactivo"}
                    </Badge>
                  </td>
                  <td className="num">
                    <Button
                      size="sm"
                      variant="secondary"
                      icon={<Pencil size={14} />}
                      onClick={() => abrirEdicion(farmaco)}
                    >
                      Editar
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
        title={editing ? "Editar fármaco" : "Nuevo fármaco"}
        onClose={() => setModalOpen(false)}
        footer={
          <>
            <Button variant="secondary" onClick={() => setModalOpen(false)}>
              Cancelar
            </Button>
            <Button loading={saving} onClick={() => void guardar()}>
              Guardar
            </Button>
          </>
        }
      >
        <div className="grid" style={{ gap: 12 }}>
          <Input
            label="Principio activo"
            value={form.nombreBase}
            onChange={(event) =>
              setForm({ ...form, nombreBase: event.target.value })
            }
            placeholder="Ej. Paracetamol"
            hint="El nombre del fármaco se genera con el principio activo y la concentración."
          />
          <Input
            label="Concentración de referencia"
            value={form.concentracionReferencia}
            onChange={(event) =>
              setForm({ ...form, concentracionReferencia: event.target.value })
            }
            placeholder="Ej. 500 mg"
            hint="Se precarga en el producto; puedes usar varias concentraciones del mismo principio activo."
          />
          <Input
            label="Sinónimos"
            value={form.sinonimos}
            onChange={(event) =>
              setForm({ ...form, sinonimos: event.target.value })
            }
            placeholder="Ej. Acetaminofén"
            hint="Permiten encontrar este fármaco al buscar por otro nombre."
          />
          <Input
            label="Descripción"
            value={form.descripcion}
            onChange={(event) =>
              setForm({ ...form, descripcion: event.target.value })
            }
          />
          <label className="row" style={{ gap: 8 }}>
            <input
              type="checkbox"
              checked={form.activo}
              onChange={(event) =>
                setForm({ ...form, activo: event.target.checked })
              }
            />
            Activo
          </label>
        </div>
      </Modal>
    </div>
  );
}
