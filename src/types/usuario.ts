export type Rol = "admin" | "cajero";

export interface Usuario {
  id: number;
  nombre: string;
  usuario: string;
  rol: Rol;
  activo: boolean;
  lastLogin: string | null;
  createdAt: string;
}

export interface CrearUsuarioInput {
  nombre: string;
  usuario: string;
  password: string;
  rol: Rol;
}

export interface CambiarPasswordInput {
  usuarioId: number;
  passwordActual?: string | null;
  passwordNueva: string;
}
