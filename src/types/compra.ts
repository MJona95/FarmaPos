export interface CompraItem {
  id: number;
  compraId: number;
  medicamentoId: number;
  cantidad: number;
  costoUnitario: number;
  subtotal: number;
  loteCodigo: string | null;
  fechaVencimiento: string | null;
}

export interface Compra {
  id: number;
  proveedorId: number | null;
  numeroFactura: string | null;
  fecha: string;
  subtotal: number;
  impuesto: number;
  total: number;
  estado: string;
  notas: string | null;
  createdAt: string;
}

export interface CompraDetalle extends Compra {
  items: CompraItem[];
}

export interface CompraItemInput {
  medicamentoId: number;
  cantidad: number;
  costoUnitario: number;
  loteCodigo?: string | null;
  fechaVencimiento: string;
}

export interface CompraInput {
  proveedorId?: number | null;
  numeroFactura?: string | null;
  fecha?: string | null;
  impuesto?: number;
  notas?: string | null;
  items: CompraItemInput[];
}
