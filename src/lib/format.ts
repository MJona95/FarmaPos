import type { Medicamento } from "../types/medicamento";

export function composicionMedicamento(medicamento: Medicamento): string {
  if (medicamento.componentes.length > 0) {
    return medicamento.componentes
      .map((componente) =>
        `${componente.nombreFarmaco} ${componente.concentracion}`.trim(),
      )
      .join(" + ");
  }
  return [medicamento.principioActivo, medicamento.concentracion]
    .filter(Boolean)
    .join(" ");
}

export function money(value: number | null | undefined, symbol = "$"): string {
  const safe = typeof value === "number" && Number.isFinite(value) ? value : 0;
  return `${symbol}${safe.toFixed(2)}`;
}

export function dateOnly(value: string | null | undefined): string {
  if (!value) {
    return "—";
  }
  return value.slice(0, 10);
}

export function dateTime(value: string | null | undefined): string {
  if (!value) {
    return "—";
  }
  return value.replace("T", " ").slice(0, 16);
}

export function todayISO(): string {
  return new Date().toISOString().slice(0, 10);
}

export function daysUntil(value: string | null | undefined): number {
  if (!value) {
    return 0;
  }
  const target = new Date(`${value.slice(0, 10)}T00:00:00`).getTime();
  const today = new Date();
  today.setHours(0, 0, 0, 0);
  return Math.ceil((target - today.getTime()) / 86_400_000);
}
