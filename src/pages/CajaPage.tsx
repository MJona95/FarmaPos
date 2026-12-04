import { useCallback, useEffect, useState } from "react";
import { ArrowDownCircle, ArrowUpCircle, Lock, Wallet } from "lucide-react";
import {
  Badge,
  Button,
  Card,
  Input,
  Select,
  Table,
  useToast,
} from "../components/ui";
import { dateTime, money } from "../lib/format";
import { toMessage } from "../lib/errors";
import {
  abrirCaja,
  cerrarCaja,
  obtenerCaja,
  obtenerCajaAbierta,
  registrarMovimientoCaja,
} from "../services/caja";
import type { CajaSesion } from "../types/caja";
import type { CajaSesionDetalle } from "../types/reporte";

export function CajaPage() {
  const { notify } = useToast();

  const [caja, setCaja] = useState<CajaSesion | null>(null);
  const [detalle, setDetalle] = useState<CajaSesionDetalle | null>(null);
  const [loading, setLoading] = useState(false);

  const [montoInicial, setMontoInicial] = useState("0");
  const [notas, setNotas] = useState("");

  const [tipo, setTipo] = useState<"ingreso" | "egreso">("ingreso");
  const [monto, setMonto] = useState("");
  const [descripcion, setDescripcion] = useState("");

  const [montoReal, setMontoReal] = useState("");

  const cargar = useCallback(async () => {
    const abierta = await obtenerCajaAbierta();
    setCaja(abierta);
    if (abierta) {
      setDetalle(await obtenerCaja(abierta.id));
    } else {
      setDetalle(null);
    }
  }, []);

  useEffect(() => {
    void cargar().catch((err) => notify(toMessage(err), "error"));
  }, [cargar, notify]);

  const abrir = async () => {
    setLoading(true);
    try {
      await abrirCaja({
        montoInicial: Number(montoInicial) || 0,
        notas: notas.trim() || null,
      });
      notify("Caja abierta", "success");
      setNotas("");
      await cargar();
    } catch (err) {
      notify(toMessage(err), "error");
    } finally {
      setLoading(false);
    }
  };

  const movimiento = async () => {
    if (!caja) {
      return;
    }
    const valor = Number(monto) || 0;
    if (valor <= 0) {
      notify("El monto debe ser mayor que cero", "error");
      return;
    }
    setLoading(true);
    try {
      await registrarMovimientoCaja({
        cajaSesionId: caja.id,
        tipo,
        monto: valor,
        descripcion: descripcion.trim() || null,
        referencia: null,
      });
      notify("Movimiento registrado", "success");
      setMonto("");
      setDescripcion("");
      await cargar();
    } catch (err) {
      notify(toMessage(err), "error");
    } finally {
      setLoading(false);
    }
  };

  const cerrar = async () => {
    if (!caja) {
      return;
    }
    if (!window.confirm("¿Cerrar la caja y registrar el arqueo?")) {
      return;
    }
    setLoading(true);
    try {
      await cerrarCaja(caja.id, Number(montoReal) || 0);
      notify("Caja cerrada", "success");
      setMontoReal("");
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
          <h1 className="page-title">Caja</h1>
          <p className="page-subtitle">
            Apertura, movimientos y cierre con arqueo.
          </p>
        </div>
        {caja ? (
          <Badge tone="success">Caja abierta</Badge>
        ) : (
          <Badge tone="warning">Caja cerrada</Badge>
        )}
      </div>

      {!caja ? (
        <Card title="Abrir caja">
          <div className="grid grid-2" style={{ gap: 12, maxWidth: 520 }}>
            <Input
              label="Monto inicial"
              type="number"
              min="0"
              step="0.01"
              value={montoInicial}
              onChange={(event) => setMontoInicial(event.target.value)}
            />
            <Input
              label="Notas"
              value={notas}
              onChange={(event) => setNotas(event.target.value)}
              placeholder="Turno, observaciones…"
            />
          </div>
          <Button
            style={{ marginTop: 14 }}
            icon={<Wallet size={16} />}
            loading={loading}
            onClick={() => void abrir()}
          >
            Abrir caja
          </Button>
        </Card>
      ) : (
        <>
          <div className="grid grid-4">
            <Card>
              <div className="kpi-label">Monto inicial</div>
              <div className="kpi-value">{money(detalle?.montoInicial)}</div>
            </Card>
            <Card>
              <div className="kpi-label">Ventas efectivo</div>
              <div className="kpi-value">
                {money(detalle?.ventasEfectivo)}
              </div>
            </Card>
            <Card>
              <div className="kpi-label">Esperado en caja</div>
              <div className="kpi-value">
                {money(detalle?.montoEsperado)}
              </div>
            </Card>
            <Card>
              <div className="kpi-label">Ingresos / Egresos</div>
              <div className="kpi-value">
                {money(detalle?.ingresos)} / {money(detalle?.egresos)}
              </div>
            </Card>
          </div>

          <div className="grid grid-2">
            <Card title="Registrar movimiento">
              <div className="grid" style={{ gap: 12 }}>
                <Select
                  label="Tipo"
                  value={tipo}
                  onChange={(event) =>
                    setTipo(event.target.value as "ingreso" | "egreso")
                  }
                >
                  <option value="ingreso">Ingreso</option>
                  <option value="egreso">Egreso</option>
                </Select>
                <Input
                  label="Monto"
                  type="number"
                  min="0"
                  step="0.01"
                  value={monto}
                  onChange={(event) => setMonto(event.target.value)}
                />
                <Input
                  label="Descripción"
                  value={descripcion}
                  onChange={(event) => setDescripcion(event.target.value)}
                />
                <Button
                  loading={loading}
                  icon={
                    tipo === "ingreso" ? (
                      <ArrowDownCircle size={16} />
                    ) : (
                      <ArrowUpCircle size={16} />
                    )
                  }
                  onClick={() => void movimiento()}
                >
                  Registrar {tipo}
                </Button>
              </div>
            </Card>

            <Card title="Cerrar caja">
              <p className="hint" style={{ marginBottom: 12 }}>
                Esperado: {money(detalle?.montoEsperado)}. Ingresa el monto
                real contado para calcular la diferencia.
              </p>
              <Input
                label="Monto real"
                type="number"
                min="0"
                step="0.01"
                value={montoReal}
                onChange={(event) => setMontoReal(event.target.value)}
              />
              <Button
                variant="danger"
                style={{ marginTop: 14 }}
                icon={<Lock size={16} />}
                loading={loading}
                onClick={() => void cerrar()}
              >
                Cerrar caja
              </Button>
            </Card>
          </div>

          <Card title="Movimientos de la sesión">
            {!detalle || detalle.movimientos.length === 0 ? (
              <div className="empty">Sin movimientos registrados</div>
            ) : (
              <Table>
                <thead>
                  <tr>
                    <th>Tipo</th>
                    <th>Descripción</th>
                    <th>Fecha</th>
                    <th className="num">Monto</th>
                  </tr>
                </thead>
                <tbody>
                  {detalle.movimientos.map((mov) => (
                    <tr key={mov.id}>
                      <td>
                        <Badge
                          tone={mov.tipo === "egreso" ? "danger" : "success"}
                        >
                          {mov.tipo}
                        </Badge>
                      </td>
                      <td>{mov.descripcion ?? "—"}</td>
                      <td>{dateTime(mov.createdAt)}</td>
                      <td className="num">{money(mov.monto)}</td>
                    </tr>
                  ))}
                </tbody>
              </Table>
            )}
          </Card>
        </>
      )}
    </div>
  );
}
