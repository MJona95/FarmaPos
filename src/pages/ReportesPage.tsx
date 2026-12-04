import { useState } from "react";
import { BarChart3, Calendar, FileText, Package, Wallet } from "lucide-react";
import { Button, Card, Input, useToast } from "../components/ui";
import { todayISO } from "../lib/format";
import { toMessage } from "../lib/errors";
import {
  generarReporteCajaPdf,
  generarReporteInventarioPdf,
  generarReporteVencimientosPdf,
  generarReporteVentasPdf,
} from "../services/impresion";

export function ReportesPage() {
  const { notify } = useToast();

  const [desde, setDesde] = useState(todayISO());
  const [hasta, setHasta] = useState(todayISO());
  const [dias, setDias] = useState("90");
  const [generando, setGenerando] = useState<string | null>(null);

  const ejecutar = async (clave: string, accion: () => Promise<{ nombre: string }>) => {
    setGenerando(clave);
    try {
      const archivo = await accion();
      notify(`Reporte guardado: ${archivo.nombre}`, "success");
    } catch (err) {
      notify(toMessage(err), "error");
    } finally {
      setGenerando(null);
    }
  };

  return (
    <div className="grid" style={{ gap: 16 }}>
      <div className="page-header">
        <div>
          <h1 className="page-title">Reportes</h1>
          <p className="page-subtitle">
            Genera PDFs y se abrirán automáticamente con el visor del sistema.
          </p>
        </div>
      </div>

      <Card title="Rango de fechas">
        <div className="grid grid-2" style={{ gap: 12, maxWidth: 520 }}>
          <Input
            label="Desde"
            type="date"
            value={desde}
            onChange={(event) => setDesde(event.target.value)}
          />
          <Input
            label="Hasta"
            type="date"
            value={hasta}
            onChange={(event) => setHasta(event.target.value)}
          />
        </div>
      </Card>

      <div className="grid grid-2">
        <Card>
          <div className="spread" style={{ marginBottom: 12 }}>
            <div className="row">
              <BarChart3 size={18} />
              <span className="card-title">Ventas</span>
            </div>
            <FileText size={18} className="muted" />
          </div>
          <p className="hint" style={{ marginBottom: 14 }}>
            Totales, métodos de pago y productos más vendidos en el rango.
          </p>
          <Button
            icon={<FileText size={16} />}
            loading={generando === "ventas"}
            onClick={() =>
              void ejecutar("ventas", () =>
                generarReporteVentasPdf(desde, hasta),
              )
            }
          >
            Generar reporte de ventas
          </Button>
        </Card>

        <Card>
          <div className="spread" style={{ marginBottom: 12 }}>
            <div className="row">
              <Wallet size={18} />
              <span className="card-title">Caja</span>
            </div>
            <FileText size={18} className="muted" />
          </div>
          <p className="hint" style={{ marginBottom: 14 }}>
            Sesiones de caja, arqueos y diferencias en el rango.
          </p>
          <Button
            icon={<FileText size={16} />}
            loading={generando === "caja"}
            onClick={() =>
              void ejecutar("caja", () =>
                generarReporteCajaPdf(desde, hasta),
              )
            }
          >
            Generar reporte de caja
          </Button>
        </Card>

        <Card>
          <div className="spread" style={{ marginBottom: 12 }}>
            <div className="row">
              <Package size={18} />
              <span className="card-title">Inventario</span>
            </div>
            <FileText size={18} className="muted" />
          </div>
          <p className="hint" style={{ marginBottom: 14 }}>
            Existencias, valorización y productos bajo mínimo.
          </p>
          <Button
            icon={<FileText size={16} />}
            loading={generando === "inventario"}
            onClick={() =>
              void ejecutar("inventario", () => generarReporteInventarioPdf())
            }
          >
            Generar reporte de inventario
          </Button>
        </Card>

        <Card>
          <div className="spread" style={{ marginBottom: 12 }}>
            <div className="row">
              <Calendar size={18} />
              <span className="card-title">Vencimientos</span>
            </div>
            <FileText size={18} className="muted" />
          </div>
          <div style={{ maxWidth: 160, marginBottom: 14 }}>
            <Input
              label="Días"
              type="number"
              min="1"
              step="1"
              value={dias}
              onChange={(event) => setDias(event.target.value)}
            />
          </div>
          <Button
            icon={<FileText size={16} />}
            loading={generando === "vencimientos"}
            onClick={() =>
              void ejecutar("vencimientos", () =>
                generarReporteVencimientosPdf(Number(dias) || 90),
              )
            }
          >
            Generar reporte de vencimientos
          </Button>
        </Card>
      </div>
    </div>
  );
}
