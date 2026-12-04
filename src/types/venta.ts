export interface Venta {
  id: number;
  numeroTicket: string;
  fecha: string;
  subtotal: number;
  impuesto: number;
  descuento: number;
  total: number;
  metodoPago: string;
  montoRecibido: number;
  cambio: number;
  estado: string;
  createdAt: string;
}

export interface VentaItem {
  id: number;
  ventaId: number;
  medicamentoId: number;
  loteId: number | null;
  nombreMedicamento: string;
  cantidad: number;
  precioUnitario: number;
  descuento: number;
  subtotal: number;
}

export interface VentaDetalle extends Venta {
  items: VentaItem[];
}

export interface VentaItemInput {
  medicamentoId: number;
  cantidad: number;
  descuento?: number;
  precioUnitario?: number | null;
}

export interface VentaInput {
  metodoPago: string;
  montoRecibido: number;
  descuento?: number;
  impuesto?: number;
  cajaSesionId?: number | null;
  items: VentaItemInput[];
}
