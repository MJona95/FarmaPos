import { useCallback, useEffect, useState } from "react";
import type { ChangeEvent } from "react";
import { Save } from "lucide-react";
import { Button, Card, Input, useToast } from "../components/ui";
import { toMessage } from "../lib/errors";
import { getConfig, setConfig } from "../services/config";
import type { ConfigEmpresa } from "../types/config";

const EMPTY: ConfigEmpresa = {
  nombre: "",
  direccion: "",
  telefono: "",
  identificacion: "",
  moneda: "$",
  pieTicket: "",
};

export function ConfigPage() {
  const { notify } = useToast();

  const [config, setConfigState] = useState<ConfigEmpresa>(EMPTY);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);

  const cargar = useCallback(async () => {
    setLoading(true);
    try {
      setConfigState(await getConfig());
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void cargar().catch((err) => notify(toMessage(err), "error"));
  }, [cargar, notify]);

  const guardar = async () => {
    setSaving(true);
    try {
      const actualizada = await setConfig(config);
      setConfigState(actualizada);
      notify("Configuración guardada", "success");
    } catch (err) {
      notify(toMessage(err), "error");
    } finally {
      setSaving(false);
    }
  };

  const campo = (key: keyof ConfigEmpresa) => ({
    value: config[key],
    onChange: (event: ChangeEvent<HTMLInputElement>) =>
      setConfigState({ ...config, [key]: event.target.value }),
  });

  return (
    <div className="grid" style={{ gap: 16 }}>
      <div className="page-header">
        <div>
          <h1 className="page-title">Configuración</h1>
          <p className="page-subtitle">
            Datos de la farmacia que aparecen en el ticket y los reportes.
          </p>
        </div>
        <Button
          icon={<Save size={16} />}
          loading={saving}
          disabled={loading}
          onClick={() => void guardar()}
        >
          Guardar cambios
        </Button>
      </div>

      <Card title="Datos de la empresa">
        <div className="grid grid-2" style={{ gap: 12 }}>
          <Input label="Nombre" {...campo("nombre")} />
          <Input label="Identificación" {...campo("identificacion")} />
          <Input label="Dirección" {...campo("direccion")} />
          <Input label="Teléfono" {...campo("telefono")} />
          <Input label="Símbolo de moneda" {...campo("moneda")} />
          <Input label="Pie del ticket" {...campo("pieTicket")} />
        </div>
      </Card>
    </div>
  );
}
