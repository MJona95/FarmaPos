export interface Lote {
  id: number;
  medicamentoId: number;
  compraId: number | null;
  codigoLote: string | null;
  cantidadInicial: number;
  cantidadActual: number;
  costoUnitario: number;
  fechaVencimiento: string;
  fechaIngreso: string;
  createdAt: string;
  updatedAt: string;
}

export interface LoteDetalle {
  id: number;
  medicamentoId: number;
  medicamentoNombre: string;
  codigoLote: string | null;
  cantidadActual: number;
  fechaVencimiento: string;
  diasParaVencer: number;
}
