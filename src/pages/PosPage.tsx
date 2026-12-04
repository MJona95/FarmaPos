import { useCallback, useEffect, useMemo, useState } from "react";
import {
  Minus,
  Plus,
  Printer,
  Receipt,
  Search,
  ShoppingCart,
  Trash2,
  X,
} from "lucide-react";
import { useNavigate } from "react-router-dom";
import {
  Badge,
  Button,
  Card,
  Input,
  Select,
  Table,
  useToast,
} from "../components/ui";
import { useAuth } from "../context/AuthContext";
import { composicionMedicamento, dateTime, money } from "../lib/format";
import { toMessage } from "../lib/errors";
import { obtenerCajaAbierta } from "../services/caja";
import { buscarPorCodigo, listarMedicamentos } from "../services/inventario";
import { generarTicketPdf } from "../services/impresion";
import { anularVenta, listarVentas, registrarVenta } from "../services/ventas";
import type { CajaSesion } from "../types/caja";
import type { Medicamento } from "../types/medicamento";
import type { Venta, VentaDetalle } from "../types/venta";

interface CartLine {
  medicamento: Medicamento;
  cantidad: number;
}

export function PosPage() {
  const { isAdmin } = useAuth();
  const { notify } = useToast();
  const navigate = useNavigate();

  const [busqueda, setBusqueda] = useState("");
  const [resultados, setResultados] = useState<Medicamento[]>([]);
  const [cart, setCart] = useState<CartLine[]>([]);
  const [metodoPago, setMetodoPago] = useState("efectivo");
  const [montoRecibido, setMontoRecibido] = useState("");
  const [descuento, setDescuento] = useState("");
  const [impuesto, setImpuesto] = useState("");
  const [caja, setCaja] = useState<CajaSesion | null>(null);
  const [ventas, setVentas] = useState<Venta[]>([]);
  const [ultimaVenta, setUltimaVenta] = useState<VentaDetalle | null>(null);
  const [loading, setLoading] = useState(false);
  const [buscando, setBuscando] = useState(false);

  const cargar = useCallback(async () => {
    const [medicamentos, cajaAbierta, recientes] = await Promise.all([
      listarMedicamentos(undefined, true),
      obtenerCajaAbierta(),
      listarVentas(8),
    ]);
    setResultados(medicamentos);
    setCaja(cajaAbierta);
    setVentas(recientes);
  }, []);

  useEffect(() => {
    void cargar().catch((err) => notify(toMessage(err), "error"));
  }, [cargar, notify]);

  const agregar = (medicamento: Medicamento) => {
    const existente = cart.find(
      (linea) => linea.medicamento.id === medicamento.id,
    );
    if (medicamento.stockActual <= 0) {
      notify("Sin stock disponible para este medicamento", "error");
      return;
    }
    if (existente && existente.cantidad >= medicamento.stockActual) {
      notify("No hay más unidades disponibles", "error");
      return;
    }
    setCart((prev) => {
      const linea = prev.find(
        (item) => item.medicamento.id === medicamento.id,
      );
      if (!linea) {
        return [...prev, { medicamento, cantidad: 1 }];
      }
      return prev.map((item) =>
        item.medicamento.id === medicamento.id
          ? { ...item, cantidad: item.cantidad + 1 }
          : item,
      );
    });
  };

  const buscar = async () => {
    const termino = busqueda.trim();
    setBuscando(true);
    try {
      if (!termino) {
        setResultados(await listarMedicamentos(undefined, true));
        return;
      }
      const encontrados = await listarMedicamentos(termino, true);
      if (encontrados.length === 0) {
        const exacto = await buscarPorCodigo(termino);
        if (exacto) {
          agregar(exacto);
          setBusqueda("");
          setResultados(await listarMedicamentos(undefined, true));
        } else {
          setResultados([]);
          notify("No se encontraron medicamentos", "info");
        }
        return;
      }
      setResultados(encontrados);
    } catch (err) {
      notify(toMessage(err), "error");
    } finally {
      setBuscando(false);
    }
  };

  const cambiarCantidad = (id: number, delta: number) => {
    setCart((prev) =>
      prev.map((linea) => {
        if (linea.medicamento.id !== id) {
          return linea;
        }
        const max = linea.medicamento.stockActual;
        const cantidad = Math.min(max, Math.max(1, linea.cantidad + delta));
        return { ...linea, cantidad };
      }),
    );
  };

  const quitar = (id: number) => {
    setCart((prev) =>
      prev.filter((linea) => linea.medicamento.id !== id),
    );
  };

  const subtotal = useMemo(
    () =>
      cart.reduce(
        (total, linea) =>
          total + linea.medicamento.precioVenta * linea.cantidad,
        0,
      ),
    [cart],
  );

  const descuentoNum = Number(descuento) || 0;
  const impuestoNum = Number(impuesto) || 0;
  const total = Math.max(0, subtotal + impuestoNum - descuentoNum);
  const recibidoNum = Number(montoRecibido) || 0;
  const cambio = Math.max(0, recibidoNum - total);

  const cobrar = async () => {
    if (cart.length === 0) {
      notify("Agrega productos al carrito", "error");
      return;
    }
    if (metodoPago === "efectivo" && recibidoNum < total) {
      notify("El monto recibido es insuficiente", "error");
      return;
    }

    setLoading(true);
    try {
      const detalle = await registrarVenta({
        metodoPago,
        montoRecibido: metodoPago === "efectivo" ? recibidoNum : total,
        descuento: descuentoNum,
        impuesto: impuestoNum,
        cajaSesionId: caja?.id ?? null,
        items: cart.map((linea) => ({
          medicamentoId: linea.medicamento.id,
          cantidad: linea.cantidad,
        })),
      });
      setUltimaVenta(detalle);
      setCart([]);
      setMontoRecibido("");
      setDescuento("");
      setImpuesto("");
      notify(`Venta ${detalle.numeroTicket} registrada`, "success");
      await cargar();
    } catch (err) {
      notify(toMessage(err), "error");
    } finally {
      setLoading(false);
    }
  };

  const imprimir = async (ventaId: number) => {
    try {
      const archivo = await generarTicketPdf(ventaId);
      notify(`Ticket guardado: ${archivo.nombre}`, "success");
    } catch (err) {
      notify(toMessage(err), "error");
    }
  };

  const anular = async (id: number) => {
    if (!window.confirm("¿Anular esta venta y devolver el stock?")) {
      return;
    }
    try {
      await anularVenta(id);
      notify("Venta anulada", "success");
      await cargar();
    } catch (err) {
      notify(toMessage(err), "error");
    }
  };

  return (
    <div className="grid" style={{ gap: 16 }}>
      <div className="page-header">
        <div>
          <h1 className="page-title">Punto de venta</h1>
          <p className="page-subtitle">
            Busca, agrega al carrito y cobra la venta.
          </p>
        </div>
        <div className="row">
          {caja ? (
            <Badge tone="success">Caja abierta</Badge>
          ) : (
            <Badge tone="warning">Caja cerrada</Badge>
          )}
          {!caja ? (
            <Button
              variant="secondary"
              size="sm"
              onClick={() => navigate("/caja")}
            >
              Abrir caja
            </Button>
          ) : null}
        </div>
      </div>

      <div className="pos-grid">
        <Card title="Buscar medicamentos">
          <div className="row" style={{ marginBottom: 14 }}>
            <div style={{ flex: 1 }}>
              <Input
                name="busqueda"
                placeholder="Nombre o código de barras"
                value={busqueda}
                onChange={(event) => setBusqueda(event.target.value)}
                onKeyDown={(event) => {
                  if (event.key === "Enter") {
                    event.preventDefault();
                    void buscar();
                  }
                }}
              />
            </div>
            <Button
              variant="secondary"
              icon={<Search size={16} />}
              loading={buscando}
              onClick={() => void buscar()}
            >
              Buscar
            </Button>
          </div>

          {resultados.length === 0 ? (
            <div className="empty">
              <Search size={28} />
              <span>Sin resultados</span>
            </div>
          ) : (
            <Table>
              <thead>
                <tr>
                  <th>Producto</th>
                  <th className="num">Precio</th>
                  <th className="num">Stock</th>
                  <th />
                </tr>
              </thead>
              <tbody>
                {resultados.map((medicamento) => (
                  <tr key={medicamento.id}>
                    <td>
                      <div style={{ fontWeight: 600 }}>
                        {medicamento.nombre}
                      </div>
                      <div className="muted" style={{ fontSize: 12 }}>
                        {medicamento.presentacion ?? "—"}
                      </div>
                      {composicionMedicamento(medicamento) ? (
                        <div className="muted" style={{ fontSize: 12 }}>
                          {composicionMedicamento(medicamento)}
                        </div>
                      ) : null}
                    </td>
                    <td className="num">{money(medicamento.precioVenta)}</td>
                    <td className="num">
                      <Badge
                        tone={
                          medicamento.stockActual <= medicamento.stockMinimo
                            ? "warning"
                            : "neutral"
                        }
                      >
                        {medicamento.stockActual}
                      </Badge>
                    </td>
                    <td className="num">
                      <Button
                        size="sm"
                        variant="secondary"
                        icon={<Plus size={14} />}
                        onClick={() => agregar(medicamento)}
                      >
                        Agregar
                      </Button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </Table>
          )}
        </Card>

        <Card title="Carrito">
          {cart.length === 0 ? (
            <div className="empty">
              <ShoppingCart size={28} />
              <span>El carrito está vacío</span>
            </div>
          ) : (
            <div className="cart-list">
              {cart.map((linea) => (
                <div className="cart-item" key={linea.medicamento.id}>
                  <div>
                    <div style={{ fontWeight: 600 }}>
                      {linea.medicamento.nombre}
                    </div>
                    {composicionMedicamento(linea.medicamento) ? (
                      <div className="muted" style={{ fontSize: 12 }}>
                        {composicionMedicamento(linea.medicamento)}
                      </div>
                    ) : null}
                    <div className="muted" style={{ fontSize: 12 }}>
                      {money(linea.medicamento.precioVenta)} c/u
                    </div>
                    <div className="qty" style={{ marginTop: 8 }}>
                      <button
                        onClick={() =>
                          cambiarCantidad(linea.medicamento.id, -1)
                        }
                      >
                        <Minus size={14} />
                      </button>
                      <span>{linea.cantidad}</span>
                      <button
                        onClick={() =>
                          cambiarCantidad(linea.medicamento.id, 1)
                        }
                      >
                        <Plus size={14} />
                      </button>
                    </div>
                  </div>
                  <div
                    style={{
                      display: "flex",
                      flexDirection: "column",
                      alignItems: "flex-end",
                      gap: 8,
                    }}
                  >
                    <strong>
                      {money(
                        linea.medicamento.precioVenta * linea.cantidad,
                      )}
                    </strong>
                    <button
                      className="icon-btn"
                      onClick={() => quitar(linea.medicamento.id)}
                      aria-label="Quitar"
                    >
                      <Trash2 size={16} />
                    </button>
                  </div>
                </div>
              ))}
            </div>
          )}

          <div className="divider" />

          <div className="grid grid-2" style={{ gap: 10 }}>
            <Select
              label="Método de pago"
              value={metodoPago}
              onChange={(event) => setMetodoPago(event.target.value)}
            >
              <option value="efectivo">Efectivo</option>
              <option value="tarjeta">Tarjeta</option>
              <option value="transferencia">Transferencia</option>
            </Select>
            <Input
              label="Monto recibido"
              type="number"
              min="0"
              step="0.01"
              value={montoRecibido}
              onChange={(event) => setMontoRecibido(event.target.value)}
              disabled={metodoPago !== "efectivo"}
            />
            <Input
              label="Descuento"
              type="number"
              min="0"
              step="0.01"
              value={descuento}
              onChange={(event) => setDescuento(event.target.value)}
            />
            <Input
              label="Impuesto"
              type="number"
              min="0"
              step="0.01"
              value={impuesto}
              onChange={(event) => setImpuesto(event.target.value)}
            />
          </div>

          <div className="totals">
            <div className="line">
              <span>Subtotal</span>
              <span>{money(subtotal)}</span>
            </div>
            <div className="line">
              <span>Descuento</span>
              <span>-{money(descuentoNum)}</span>
            </div>
            <div className="line">
              <span>Impuesto</span>
              <span>{money(impuestoNum)}</span>
            </div>
            <div className="total">
              <span>Total</span>
              <span>{money(total)}</span>
            </div>
            <div className="line">
              <span>Cambio</span>
              <span>{money(cambio)}</span>
            </div>
          </div>

          <Button
            className="btn-block"
            style={{ marginTop: 14 }}
            loading={loading}
            icon={<Receipt size={16} />}
            onClick={() => void cobrar()}
          >
            Cobrar
          </Button>
        </Card>
      </div>

      {ultimaVenta ? (
        <Card title="Última venta">
          <div className="spread" style={{ marginBottom: 12 }}>
            <div>
              <div style={{ fontWeight: 700 }}>
                Ticket {ultimaVenta.numeroTicket}
              </div>
              <div className="muted" style={{ fontSize: 12 }}>
                {dateTime(ultimaVenta.createdAt)} ·{" "}
                {money(ultimaVenta.total)}
              </div>
            </div>
            <div className="row">
              <Button
                size="sm"
                icon={<Printer size={14} />}
                onClick={() => void imprimir(ultimaVenta.id)}
              >
                Imprimir ticket
              </Button>
              <button
                className="icon-btn"
                onClick={() => setUltimaVenta(null)}
                aria-label="Cerrar"
              >
                <X size={16} />
              </button>
            </div>
          </div>
          <Table>
            <thead>
              <tr>
                <th>Producto</th>
                <th className="num">Cant.</th>
                <th className="num">Precio</th>
                <th className="num">Subtotal</th>
              </tr>
            </thead>
            <tbody>
              {ultimaVenta.items.map((item) => (
                <tr key={item.id}>
                  <td>{item.nombreMedicamento}</td>
                  <td className="num">{item.cantidad}</td>
                  <td className="num">{money(item.precioUnitario)}</td>
                  <td className="num">{money(item.subtotal)}</td>
                </tr>
              ))}
            </tbody>
          </Table>
        </Card>
      ) : null}

      <Card title="Ventas recientes">
        {ventas.length === 0 ? (
          <div className="empty">Aún no hay ventas registradas</div>
        ) : (
          <Table>
            <thead>
              <tr>
                <th>Ticket</th>
                <th>Fecha</th>
                <th>Pago</th>
                <th className="num">Total</th>
                <th>Estado</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {ventas.map((venta) => (
                <tr key={venta.id}>
                  <td className="mono">{venta.numeroTicket}</td>
                  <td>{dateTime(venta.fecha)}</td>
                  <td style={{ textTransform: "capitalize" }}>
                    {venta.metodoPago}
                  </td>
                  <td className="num">{money(venta.total)}</td>
                  <td>
                    <Badge
                      tone={
                        venta.estado === "anulada" ? "danger" : "success"
                      }
                    >
                      {venta.estado}
                    </Badge>
                  </td>
                  <td className="num">
                    <div className="row" style={{ justifyContent: "flex-end" }}>
                      <Button
                        size="sm"
                        variant="ghost"
                        icon={<Printer size={14} />}
                        onClick={() => void imprimir(venta.id)}
                      >
                        Ticket
                      </Button>
                      {isAdmin && venta.estado !== "anulada" ? (
                        <Button
                          size="sm"
                          variant="danger"
                          onClick={() => void anular(venta.id)}
                        >
                          Anular
                        </Button>
                      ) : null}
                    </div>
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
