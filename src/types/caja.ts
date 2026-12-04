export interface CajaSesion {
  id: number;
  fechaApertura: string;
  fechaCierre: string | null;
  montoInicial: number;
  montoFinalEsperado: number | null;
  montoFinalReal: number | null;
  diferencia: number | null;
  estado: string;
  notas: string | null;
}

export interface AbrirCajaInput {
  montoInicial: number;
  notas?: string | null;
}

export interface MovimientoCajaInput {
  cajaSesionId: number;
  tipo: "ingreso" | "egreso";
  monto: number;
  descripcion?: string | null;
  referencia?: string | null;
}
