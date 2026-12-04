import type { CajaSesion } from "./caja";

export interface ArchivoGenerado {
  path: string;
  nombre: string;
}

export interface ResumenMetodoPago {
  metodoPago: string;
  cantidad: number;
  total: number;
}

export interface ProductoVendido {
  medicamentoId: number;
  nombre: string;
  cantidad: number;
  total: number;
}

export interface ReporteVentas {
  desde: string;
  hasta: string;
  totalVentas: number;
  subtotal: number;
  impuesto: number;
  descuento: number;
  cantidadTickets: number;
  ticketPromedio: number;
  cantidadAnuladas: number;
  totalAnuladas: number;
  porMetodoPago: ResumenMetodoPago[];
  topProductos: ProductoVendido[];
}

export interface ItemInventario {
  medicamentoId: number;
  nombre: string;
  codigoBarras: string | null;
  stockActual: number;
  stockMinimo: number;
  precioCompra: number;
  precioVenta: number;
  valorCosto: number;
  valorVenta: number;
  bajoMinimo: boolean;
}

export interface ResumenInventario {
  totalItems: number;
  totalUnidades: number;
  valorCosto: number;
  valorVenta: number;
  itemsBajoMinimo: number;
}

export interface ReporteInventario {
  items: ItemInventario[];
  resumen: ResumenInventario;
}

export interface LoteVencimiento {
  medicamentoId: number;
  medicamentoNombre: string;
  loteId: number;
  codigoLote: string | null;
  cantidadActual: number;
  fechaVencimiento: string;
  diasParaVencer: number;
  costoUnitario: number;
  valor: number;
}

export interface ResumenVencimientos {
  totalLotes: number;
  lotesVencidos: number;
  lotesPorVencer: number;
  unidadesEnRiesgo: number;
  valorEnRiesgo: number;
}

export interface ReporteVencimientos {
  dias: number;
  items: LoteVencimiento[];
  resumen: ResumenVencimientos;
}

export interface CajaMovimiento {
  id: number;
  tipo: string;
  monto: number;
  descripcion: string | null;
  referencia: string | null;
  createdAt: string;
}

export interface CajaSesionDetalle {
  id: number;
  fechaApertura: string;
  fechaCierre: string | null;
  montoInicial: number;
  ventasEfectivo: number;
  ingresos: number;
  egresos: number;
  montoEsperado: number;
  montoReal: number | null;
  diferencia: number | null;
  estado: string;
  notas: string | null;
  movimientos: CajaMovimiento[];
}

export interface ReporteCaja {
  desde: string;
  hasta: string;
  sesiones: CajaSesionDetalle[];
  totalVentasEfectivo: number;
  totalIngresos: number;
  totalEgresos: number;
  totalDiferencia: number;
}

export type { CajaSesion };
