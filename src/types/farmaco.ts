export interface Farmaco {
  id: number;
  nombre: string;
  nombreBase: string | null;
  concentracionReferencia: string | null;
  descripcion: string | null;
  sinonimos: string | null;
  activo: boolean;
  createdAt: string;
  updatedAt: string;
}

export interface FarmacoInput {
  nombre: string;
  nombreBase?: string | null;
  concentracionReferencia?: string | null;
  descripcion?: string | null;
  sinonimos?: string | null;
  activo?: boolean | null;
}

export interface Componente {
  id: number;
  medicamentoId: number;
  farmacoId: number;
  nombreFarmaco: string;
  concentracion: string;
  orden: number;
}

export interface ComponenteInput {
  farmacoId: number;
  concentracion: string;
}
