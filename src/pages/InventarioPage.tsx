import { useCallback, useEffect, useState } from "react";
import { AlertTriangle, Pencil, Plus, Search, Trash2 } from "lucide-react";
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
import { composicionMedicamento, dateOnly, money } from "../lib/format";
import { toMessage } from "../lib/errors";
import { listarFarmacos } from "../services/farmacos";
import {
  actualizarMedicamento,
  crearMedicamento,
  listarMedicamentos,
  lotesPorVencer,
  stockBajo,
} from "../services/inventario";
import type { Farmaco } from "../types/farmaco";
import type { LoteDetalle } from "../types/lote";
import type { Medicamento, MedicamentoInput } from "../types/medicamento";

interface ComponenteForm {
  farmacoId: string;
  concentracion: string;
}

interface FormState {
  nombre: string;
  codigoBarras: string;
  presentacion: string;
  laboratorio: string;
  precioCompra: string;
  precioVenta: string;
  stockMinimo: string;
  requiereReceta: boolean;
  activo: boolean;
  componentes: ComponenteForm[];
}

const EMPTY_FORM: FormState = {
  nombre: "",
  codigoBarras: "",
  presentacion: "",
  laboratorio: "",
  precioCompra: "0",
  precioVenta: "0",
  stockMinimo: "0",
  requiereReceta: false,
  activo: true,
  componentes: [],
};

export function InventarioPage() {
  const { notify } = useToast();

  const [medicamentos, setMedicamentos] = useState<Medicamento[]>([]);
  const [bajoMinimo, setBajoMinimo] = useState<Medicamento[]>([]);
  const [vencimientos, setVencimientos] = useState<LoteDetalle[]>([]);
  const [farmacos, setFarmacos] = useState<Farmaco[]>([]);
  const [busqueda, setBusqueda] = useState("");
  const [loading, setLoading] = useState(false);

  const [modalOpen, setModalOpen] = useState(false);
  const [editing, setEditing] = useState<Medicamento | null>(null);
  const [form, setForm] = useState<FormState>(EMPTY_FORM);
  const [saving, setSaving] = useState(false);

  const cargar = useCallback(
    async (termino?: string) => {
      setLoading(true);
      try {
        const [meds, bajo, vencen, catalogoFarmacos] = await Promise.all([
          listarMedicamentos(termino || undefined, false),
          stockBajo(),
          lotesPorVencer(30),
          listarFarmacos(undefined, false),
        ]);
        setMedicamentos(meds);
        setBajoMinimo(bajo);
        setVencimientos(vencen);
        setFarmacos(catalogoFarmacos);
      } finally {
        setLoading(false);
      }
    },
    [],
  );

  useEffect(() => {
    void cargar().catch((err) => notify(toMessage(err), "error"));
  }, [cargar, notify]);

  const abrirNuevo = () => {
    setEditing(null);
    setForm(EMPTY_FORM);
    setModalOpen(true);
  };

  const abrirEdicion = (medicamento: Medicamento) => {
    setEditing(medicamento);
    setForm({
      nombre: medicamento.nombre,
      codigoBarras: medicamento.codigoBarras ?? "",
      presentacion: medicamento.presentacion ?? "",
      laboratorio: medicamento.laboratorio ?? "",
      precioCompra: String(medicamento.precioCompra),
      precioVenta: String(medicamento.precioVenta),
      stockMinimo: String(medicamento.stockMinimo),
      requiereReceta: medicamento.requiereReceta,
      activo: medicamento.activo,
      componentes: medicamento.componentes.map((componente) => ({
        farmacoId: String(componente.farmacoId),
        concentracion: componente.concentracion,
      })),
    });
    setModalOpen(true);
  };

  const agregarComponente = () => {
    setForm((prev) => ({
      ...prev,
      componentes: [
        ...prev.componentes,
        { farmacoId: "", concentracion: "" },
      ],
    }));
  };

  const quitarComponente = (index: number) => {
    setForm((prev) => ({
      ...prev,
      componentes: prev.componentes.filter((_, i) => i !== index),
    }));
  };

  const actualizarComponente = (
    index: number,
    patch: Partial<ComponenteForm>,
  ) => {
    setForm((prev) => ({
      ...prev,
      componentes: prev.componentes.map((componente, i) =>
        i === index ? { ...componente, ...patch } : componente,
      ),
    }));
  };

  const seleccionarFarmaco = (index: number, farmacoId: string) => {
    const farmaco = farmacos.find(
      (item) => item.id === Number(farmacoId),
    );
    actualizarComponente(index, {
      farmacoId,
      concentracion: farmaco?.concentracionReferencia ?? "",
    });
  };

  const guardar = async () => {
    if (!form.nombre.trim()) {
      notify("El nombre es obligatorio", "error");
      return;
    }
    const componentes = form.componentes
      .filter((componente) => componente.farmacoId)
      .map((componente) => ({
        farmacoId: Number(componente.farmacoId),
        concentracion: componente.concentracion.trim(),
      }));

    const input: MedicamentoInput = {
      nombre: form.nombre.trim(),
      codigoBarras: form.codigoBarras.trim() || null,
      presentacion: form.presentacion.trim() || null,
      laboratorio: form.laboratorio.trim() || null,
      precioCompra: Number(form.precioCompra) || 0,
      precioVenta: Number(form.precioVenta) || 0,
      stockMinimo: Number(form.stockMinimo) || 0,
      requiereReceta: form.requiereReceta,
      activo: form.activo,
      componentes,
    };

    setSaving(true);
    try {
      if (editing) {
        await actualizarMedicamento(editing.id, input);
        notify("Medicamento actualizado", "success");
      } else {
        await crearMedicamento(input);
        notify("Medicamento creado", "success");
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
          <h1 className="page-title">Inventario</h1>
          <p className="page-subtitle">
            Catálogo de medicamentos, stock y alertas.
          </p>
        </div>
        <Button icon={<Plus size={16} />} onClick={abrirNuevo}>
          Nuevo medicamento
        </Button>
      </div>

      <div className="grid grid-3">
        <Card>
          <div className="kpi-label">Stock bajo mínimo</div>
          <div className="kpi-value">{bajoMinimo.length}</div>
          <div className="kpi-hint">Medicamentos que requieren reposición</div>
        </Card>
        <Card>
          <div className="kpi-label">Lotes por vencer (30 días)</div>
          <div className="kpi-value">{vencimientos.length}</div>
          <div className="kpi-hint">Revisa la sección de vencimientos</div>
        </Card>
        <Card>
          <div className="kpi-label">Medicamentos registrados</div>
          <div className="kpi-value">{medicamentos.length}</div>
          <div className="kpi-hint">Incluye activos e inactivos</div>
        </Card>
      </div>

      {bajoMinimo.length > 0 ? (
        <Card title="Alertas de stock">
          <div className="row">
            {bajoMinimo.slice(0, 12).map((medicamento) => (
              <Badge key={medicamento.id} tone="warning">
                <AlertTriangle size={12} />
                {medicamento.nombre} ({medicamento.stockActual}/
                {medicamento.stockMinimo})
              </Badge>
            ))}
          </div>
        </Card>
      ) : null}

      <Card
        title="Catálogo"
        actions={
          <div className="row">
            <Input
              name="busqueda"
              placeholder="Buscar por nombre o código"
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
        {medicamentos.length === 0 ? (
          <div className="empty">No hay medicamentos registrados</div>
        ) : (
          <Table>
            <thead>
              <tr>
                <th>Producto</th>
                <th className="num">Compra</th>
                <th className="num">Venta</th>
                <th className="num">Stock</th>
                <th className="num">Mínimo</th>
                <th>Estado</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {medicamentos.map((medicamento) => (
                <tr key={medicamento.id}>
                  <td>
                    <div style={{ fontWeight: 600 }}>{medicamento.nombre}</div>
                    <div className="muted" style={{ fontSize: 12 }}>
                      {medicamento.presentacion ?? "—"}
                      {medicamento.codigoBarras
                        ? ` · ${medicamento.codigoBarras}`
                        : ""}
                    </div>
                    <div
                      className="row"
                      style={{ gap: 6, marginTop: 4, flexWrap: "wrap" }}
                    >
                      {medicamento.componentes.length > 1 ? (
                        <Badge tone="info">compuesto</Badge>
                      ) : medicamento.componentes.length === 1 ? (
                        <Badge tone="neutral">simple</Badge>
                      ) : null}
                      <span className="muted" style={{ fontSize: 12 }}>
                        {composicionMedicamento(medicamento) || "Sin composición"}
                      </span>
                    </div>
                  </td>
                  <td className="num">{money(medicamento.precioCompra)}</td>
                  <td className="num">{money(medicamento.precioVenta)}</td>
                  <td className="num">
                    <Badge
                      tone={
                        medicamento.stockActual <= 0
                          ? "danger"
                          : medicamento.stockActual <= medicamento.stockMinimo
                            ? "warning"
                            : "success"
                      }
                    >
                      {medicamento.stockActual}
                    </Badge>
                  </td>
                  <td className="num">{medicamento.stockMinimo}</td>
                  <td>
                    <Badge tone={medicamento.activo ? "success" : "neutral"}>
                      {medicamento.activo ? "activo" : "inactivo"}
                    </Badge>
                  </td>
                  <td className="num">
                    <Button
                      size="sm"
                      variant="secondary"
                      icon={<Pencil size={14} />}
                      onClick={() => abrirEdicion(medicamento)}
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
        title={editing ? "Editar medicamento" : "Nuevo medicamento"}
        onClose={() => setModalOpen(false)}
        large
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
        <div className="grid grid-2" style={{ gap: 12 }}>
          <Input
            label="Nombre"
            value={form.nombre}
            onChange={(event) =>
              setForm({ ...form, nombre: event.target.value })
            }
          />
          <Input
            label="Código de barras"
            value={form.codigoBarras}
            onChange={(event) =>
              setForm({ ...form, codigoBarras: event.target.value })
            }
          />
          <Input
            label="Presentación"
            value={form.presentacion}
            onChange={(event) =>
              setForm({ ...form, presentacion: event.target.value })
            }
          />
          <Input
            label="Laboratorio"
            value={form.laboratorio}
            onChange={(event) =>
              setForm({ ...form, laboratorio: event.target.value })
            }
          />
          <Input
            label="Precio compra"
            type="number"
            min="0"
            step="0.01"
            value={form.precioCompra}
            onChange={(event) =>
              setForm({ ...form, precioCompra: event.target.value })
            }
          />
          <Input
            label="Precio venta"
            type="number"
            min="0"
            step="0.01"
            value={form.precioVenta}
            onChange={(event) =>
              setForm({ ...form, precioVenta: event.target.value })
            }
          />
          <Input
            label="Stock mínimo"
            type="number"
            min="0"
            step="1"
            value={form.stockMinimo}
            onChange={(event) =>
              setForm({ ...form, stockMinimo: event.target.value })
            }
          />
        </div>

        <div className="divider" style={{ margin: "16px 0" }} />

        <div className="spread" style={{ marginBottom: 10 }}>
          <div>
            <h3 className="card-title">Composición</h3>
            <p className="hint">
              Un solo fármaco = simple. Varios fármacos = compuesto.
            </p>
          </div>
          <Button
            size="sm"
            variant="secondary"
            icon={<Plus size={14} />}
            onClick={agregarComponente}
          >
            Agregar fármaco
          </Button>
        </div>

        {form.componentes.length === 0 ? (
          <div className="empty">
            {farmacos.length === 0
              ? "No hay fármacos activos. Créalos en la sección Fármacos."
              : "Sin fármacos asignados"}
          </div>
        ) : (
          <div className="grid" style={{ gap: 10 }}>
            {form.componentes.map((componente, index) => (
              <div
                key={index}
                className="row"
                style={{ gap: 10, alignItems: "flex-end" }}
              >
                <Select
                  label="Fármaco"
                  value={componente.farmacoId}
                  onChange={(event) =>
                    seleccionarFarmaco(index, event.target.value)
                  }
                >
                  <option value="">Seleccionar…</option>
                  {farmacos.map((farmaco) => (
                    <option
                      key={farmaco.id}
                      value={farmaco.id}
                      disabled={
                        !farmaco.activo &&
                        String(farmaco.id) !== componente.farmacoId
                      }
                    >
                      {farmaco.nombre}
                      {farmaco.activo ? "" : " (inactivo)"}
                    </option>
                  ))}
                </Select>
                <Input
                  label="Concentración"
                  value={componente.concentracion}
                  placeholder="Ej. 500 mg"
                  onChange={(event) =>
                    actualizarComponente(index, {
                      concentracion: event.target.value,
                    })
                  }
                />
                <Button
                  size="sm"
                  variant="secondary"
                  icon={<Trash2 size={14} />}
                  onClick={() => quitarComponente(index)}
                  aria-label="Quitar fármaco"
                />
              </div>
            ))}
          </div>
        )}

        <div className="row" style={{ marginTop: 14, gap: 20 }}>
          <label className="row" style={{ gap: 8 }}>
            <input
              type="checkbox"
              checked={form.requiereReceta}
              onChange={(event) =>
                setForm({ ...form, requiereReceta: event.target.checked })
              }
            />
            Requiere receta
          </label>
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

        {vencimientos.length > 0 ? (
          <p className="hint" style={{ marginTop: 14 }}>
            Próximo vencimiento:{" "}
            {vencimientos[0].medicamentoNombre} ·{" "}
            {dateOnly(vencimientos[0].fechaVencimiento)}
          </p>
        ) : null}
      </Modal>
    </div>
  );
}
