import { invoke } from "@tauri-apps/api/core";
import type {
  CambiarPasswordInput,
  CrearUsuarioInput,
  Usuario,
} from "../types/usuario";

export function login(usuario: string, password: string): Promise<Usuario> {
  return invoke<Usuario>("login", { usuario, password });
}

export function logout(): Promise<void> {
  return invoke<void>("logout");
}

export function getCurrentUser(): Promise<Usuario | null> {
  return invoke<Usuario | null>("get_current_user");
}

export function listarUsuarios(): Promise<Usuario[]> {
  return invoke<Usuario[]>("listar_usuarios");
}

export function crearUsuario(input: CrearUsuarioInput): Promise<Usuario> {
  return invoke<Usuario>("crear_usuario", { input });
}

export function cambiarPassword(input: CambiarPasswordInput): Promise<void> {
  return invoke<void>("cambiar_password", { input });
}
