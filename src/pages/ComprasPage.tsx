import { useCallback, useEffect, useMemo, useState } from "react";
import { Plus, Trash2, Truck } from "lucide-react";
import {
  Badge,
  Button,
  Card,
  Input,
  Select,
  Table,
  useToast,
} from "../components/ui";
import { dateOnly, money, todayISO } from "../lib/format";
import { toMessage } from "../lib/errors";
import { listarCompras, registrarCompra } from "../services/compras";
import { listarMedicamentos } from "../services/inventario";
import type { Compra, CompraItemInput } from "../types/compra";
import type { Medicamento } from "../types/medicamento";

interface ItemForm {
  medicamentoId: string;
  cantidad: string;
  costoUnitario: string;
  loteCodigo: string;
  fechaVencimiento: string;
}

function nuevoItem(): ItemForm {
  return {
    medicamentoId: "",
    cantidad: "1",
    costoUnitario: "0",
    loteCodigo: "",
    fechaVencimiento: "",
  };
}

export function ComprasPage() {
  const { notify } = useToast();

  const [medicamentos, setMedicamentos] = useState<Medicamento[]>([]);
  const [compras, setCompras] = useState<Compra[]>([]);
  const [numeroFactura, setNumeroFactura] = useState("");
  const [fecha, setFecha] = useState(todayISO());
  const [impuesto, setImpuesto] = useState("0");
  const [notas, setNotas] = useState("");
  const [items, setItems] = useState<ItemForm[]>([nuevoItem()]);
  const [loading, setLoading] = useState(false);

  const cargar = useCallback(async () => {
    const [meds, recientes] = await Promise.all([
      listarMedicamentos(undefined, false),
      listarCompras(20),
    ]);
    setMedicamentos(meds);
    setCompras(recientes);
  }, []);

  useEffect(() => {
    void cargar().catch((err) => notify(toMessage(err), "error"));
  }, [cargar, notify]);

  const subtotal = useMemo(
    () =>
      items.reduce(
        (total, item) =>
          total + (Number(item.costoUnitario) || 0) * (Number(item.cantidad) || 0),
        0,
      ),
    [items],
  );
  const total = subtotal + (Number(impuesto) || 0);

  const actualizarItem = (index: number, patch: Partial<ItemForm>) => {
    setItems((prev) =>
      prev.map((item, i) => (i === index ? { ...item, ...patch } : item)),
    );
  };

  const agregarItem = () => {
    setItems((prev) => [...prev, nuevoItem()]);
  };

  const quitarItem = (index: number) => {
    setItems((prev) => prev.filter((_, i) => i !== index));
  };

  const registrar = async () => {
    const preparados: CompraItemInput[] = [];
    for (const item of items) {
      if (!item.medicamentoId) {
        notify("Selecciona el medicamento en cada ítem", "error");
        return;
      }
      if (!item.fechaVencimiento) {
        notify("Cada ítem requiere fecha de vencimiento", "error");
        return;
      }
      const cantidad = Number(item.cantidad) || 0;
      if (cantidad <= 0) {
        notify("La cantidad debe ser mayor que cero", "error");
        return;
      }
      preparados.push({
        medicamentoId: Number(item.medicamentoId),
        cantidad,
        costoUnitario: Number(item.costoUnitario) || 0,
        loteCodigo: item.loteCodigo.trim() || null,
        fechaVencimiento: item.fechaVencimiento,
      });
    }

    if (preparados.length === 0) {
      notify("Agrega al menos un ítem", "error");
      return;
    }

    setLoading(true);
    try {
      const compra = await registrarCompra({
        numeroFactura: numeroFactura.trim() || null,
        fecha: fecha || null,
        impuesto: Number(impuesto) || 0,
        notas: notas.trim() || null,
        items: preparados,
      });
      notify(`Compra #${compra.id} registrada`, "success");
      setNumeroFactura("");
      setFecha(todayISO());
      setImpuesto("0");
      setNotas("");
      setItems([nuevoItem()]);
      await cargar();
    } catch (err) {
      notify(toMessage(err), "error");
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="grid" style={{ gap: 16 }}>
      <div className="page-header">
        <div>
          <h1 className="page-title">Compras</h1>
          <p className="page-subtitle">
            Recepción de facturas de proveedor y creación de lotes.
          </p>
        </div>
      </div>

      <Card title="Nueva compra">
        <div className="grid grid-4" style={{ gap: 12 }}>
          <Input
            label="Factura"
            value={numeroFactura}
            onChange={(event) => setNumeroFactura(event.target.value)}
            placeholder="F-0001"
          />
          <Input
            label="Fecha"
            type="date"
            value={fecha}
            onChange={(event) => setFecha(event.target.value)}
          />
          <Input
            label="Impuesto"
            type="number"
            min="0"
            step="0.01"
            value={impuesto}
            onChange={(event) => setImpuesto(event.target.value)}
          />
          <Input
            label="Notas"
            value={notas}
            onChange={(event) => setNotas(event.target.value)}
          />
        </div>

        <div className="divider" />

        <div className="spread" style={{ marginBottom: 10 }}>
          <h3 className="card-title">Ítems</h3>
          <Button
            size="sm"
            variant="secondary"
            icon={<Plus size={14} />}
            onClick={agregarItem}
          >
            Agregar ítem
          </Button>
        </div>

        <div className="grid" style={{ gap: 10 }}>
          {items.map((item, index) => (
            <div
              key={index}
              className="grid grid-4"
              style={{ gap: 10, alignItems: "end" }}
            >
              <Select
                label="Medicamento"
                value={item.medicamentoId}
                onChange={(event) =>
                  actualizarItem(index, { medicamentoId: event.target.value })
                }
              >
                <option value="">Seleccionar…</option>
                {medicamentos.map((medicamento) => (
                  <option key={medicamento.id} value={medicamento.id}>
                    {medicamento.nombre}
                  </option>
                ))}
              </Select>
              <Input
                label="Cantidad"
                type="number"
                min="1"
                step="1"
                value={item.cantidad}
                onChange={(event) =>
                  actualizarItem(index, { cantidad: event.target.value })
                }
              />
              <Input
                label="Costo unitario"
                type="number"
                min="0"
                step="0.01"
                value={item.costoUnitario}
                onChange={(event) =>
                  actualizarItem(index, { costoUnitario: event.target.value })
                }
              />
              <div className="row" style={{ gap: 8 }}>
                <Input
                  label="Lote"
                  value={item.loteCodigo}
                  onChange={(event) =>
                    actualizarItem(index, { loteCodigo: event.target.value })
                  }
                />
                <Input
                  label="Vence"
                  type="date"
                  value={item.fechaVencimiento}
                  onChange={(event) =>
                    actualizarItem(index, {
                      fechaVencimiento: event.target.value,
                    })
                  }
                />
                <button
                  className="icon-btn"
                  onClick={() => quitarItem(index)}
                  aria-label="Quitar ítem"
                  disabled={items.length === 1}
                >
                  <Trash2 size={16} />
                </button>
              </div>
            </div>
          ))}
        </div>

        <div className="spread" style={{ marginTop: 16 }}>
          <div className="muted">
            Subtotal {money(subtotal)} · Impuesto {money(Number(impuesto) || 0)}
          </div>
          <div className="row">
            <strong style={{ fontSize: 18 }}>Total {money(total)}</strong>
            <Button
              icon={<Truck size={16} />}
              loading={loading}
              onClick={() => void registrar()}
            >
              Registrar compra
            </Button>
          </div>
        </div>
      </Card>

      <Card title="Compras recientes">
        {compras.length === 0 ? (
          <div className="empty">Aún no hay compras registradas</div>
        ) : (
          <Table>
            <thead>
              <tr>
                <th>#</th>
                <th>Factura</th>
                <th>Fecha</th>
                <th className="num">Subtotal</th>
                <th className="num">Impuesto</th>
                <th className="num">Total</th>
                <th>Estado</th>
              </tr>
            </thead>
            <tbody>
              {compras.map((compra) => (
                <tr key={compra.id}>
                  <td className="mono">{compra.id}</td>
                  <td>{compra.numeroFactura ?? "—"}</td>
                  <td>{dateOnly(compra.fecha)}</td>
                  <td className="num">{money(compra.subtotal)}</td>
                  <td className="num">{money(compra.impuesto)}</td>
                  <td className="num">{money(compra.total)}</td>
                  <td>
                    <Badge tone="success">{compra.estado}</Badge>
                  </td>
                </tr>
              ))}
            </tbody>
          </Table>
        )}
      </Card>
    </div>
  );
}
