import { useCallback, useEffect, useState } from "react";
import { FileText } from "lucide-react";
import {
  Badge,
  Button,
  Card,
  Input,
  Table,
  useToast,
} from "../components/ui";
import { useAuth } from "../context/AuthContext";
import { dateOnly } from "../lib/format";
import { toMessage } from "../lib/errors";
import { lotesPorVencer } from "../services/inventario";
import { generarReporteVencimientosPdf } from "../services/impresion";
import type { LoteDetalle } from "../types/lote";

export function VencimientosPage() {
  const { isAdmin } = useAuth();
  const { notify } = useToast();

  const [dias, setDias] = useState("90");
  const [items, setItems] = useState<LoteDetalle[]>([]);
  const [loading, setLoading] = useState(false);
  const [generando, setGenerando] = useState(false);

  const cargar = useCallback(
    async (diasValor: number) => {
      setLoading(true);
      try {
        setItems(await lotesPorVencer(diasValor));
      } finally {
        setLoading(false);
      }
    },
    [],
  );

  useEffect(() => {
    void cargar(90).catch((err) => notify(toMessage(err), "error"));
  }, [cargar, notify]);

  const consultar = () => {
    const valor = Number(dias) || 90;
    void cargar(valor).catch((err) => notify(toMessage(err), "error"));
  };

  const reporte = async () => {
    setGenerando(true);
    try {
      const archivo = await generarReporteVencimientosPdf(Number(dias) || 90);
      notify(`Reporte guardado: ${archivo.nombre}`, "success");
    } catch (err) {
      notify(toMessage(err), "error");
    } finally {
      setGenerando(false);
    }
  };

  const vencidos = items.filter((item) => item.diasParaVencer <= 0).length;
  const proximos = items.filter(
    (item) => item.diasParaVencer > 0 && item.diasParaVencer <= 30,
  ).length;

  return (
    <div className="grid" style={{ gap: 16 }}>
      <div className="page-header">
        <div>
          <h1 className="page-title">Vencimientos por lote</h1>
          <p className="page-subtitle">
            Lotes ordenados por fecha de vencimiento (FEFO).
          </p>
        </div>
        <div className="row">
          <div style={{ width: 150 }}>
            <Input
              label="Días"
              type="number"
              min="1"
              step="1"
              value={dias}
              onChange={(event) => setDias(event.target.value)}
            />
          </div>
          <Button variant="secondary" loading={loading} onClick={consultar}>
            Consultar
          </Button>
          {isAdmin ? (
            <Button
              icon={<FileText size={16} />}
              loading={generando}
              onClick={() => void reporte()}
            >
              Reporte PDF
            </Button>
          ) : null}
        </div>
      </div>

      <div className="grid grid-3">
        <Card>
          <div className="kpi-label">Lotes en riesgo</div>
          <div className="kpi-value">{items.length}</div>
          <div className="kpi-hint">En los próximos {dias} días</div>
        </Card>
        <Card>
          <div className="kpi-label">Vencidos</div>
          <div className="kpi-value">{vencidos}</div>
          <div className="kpi-hint">Requieren acción inmediata</div>
        </Card>
        <Card>
          <div className="kpi-label">Vencen en 30 días</div>
          <div className="kpi-value">{proximos}</div>
          <div className="kpi-hint">Prioriza su rotación</div>
        </Card>
      </div>

      <Card title="Lotes">
        {items.length === 0 ? (
          <div className="empty">No hay lotes por vencer en el rango</div>
        ) : (
          <Table>
            <thead>
              <tr>
                <th>Medicamento</th>
                <th>Lote</th>
                <th className="num">Cantidad</th>
                <th>Vence</th>
                <th className="num">Días</th>
                <th>Estado</th>
              </tr>
            </thead>
            <tbody>
              {items.map((item) => (
                <tr key={item.id}>
                  <td style={{ fontWeight: 600 }}>{item.medicamentoNombre}</td>
                  <td className="mono">{item.codigoLote ?? "—"}</td>
                  <td className="num">{item.cantidadActual}</td>
                  <td>{dateOnly(item.fechaVencimiento)}</td>
                  <td className="num">{item.diasParaVencer}</td>
                  <td>
                    <Badge
                      tone={
                        item.diasParaVencer <= 0
                          ? "danger"
                          : item.diasParaVencer <= 30
                            ? "warning"
                            : "neutral"
                      }
                    >
                      {item.diasParaVencer <= 0 ? "vencido" : "por vencer"}
                    </Badge>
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
