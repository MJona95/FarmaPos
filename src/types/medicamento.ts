import type { Componente, ComponenteInput } from "./farmaco";

export interface Medicamento {
  id: number;
  codigoBarras: string | null;
  nombre: string;
  principioActivo: string | null;
  presentacion: string | null;
  concentracion: string | null;
  laboratorio: string | null;
  proveedorId: number | null;
  precioCompra: number;
  precioVenta: number;
  stockMinimo: number;
  requiereReceta: boolean;
  activo: boolean;
  stockActual: number;
  componentes: Componente[];
  createdAt: string;
  updatedAt: string;
}

export interface MedicamentoInput {
  codigoBarras?: string | null;
  nombre: string;
  principioActivo?: string | null;
  presentacion?: string | null;
  concentracion?: string | null;
  laboratorio?: string | null;
  proveedorId?: number | null;
  precioCompra?: number | null;
  precioVenta?: number | null;
  stockMinimo?: number | null;
  requiereReceta?: boolean | null;
  activo?: boolean | null;
  componentes?: ComponenteInput[];
}
