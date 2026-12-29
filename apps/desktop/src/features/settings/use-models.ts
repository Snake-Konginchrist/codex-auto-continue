import type { AgentModel } from "@cac/shared";
import { useEffect, useState } from "react";

import { loadBackend } from "../../api";

/** 当前账号可以使用的模型。无法取得时为空，仍可使用默认模型。 */
export function useModels(): AgentModel[] {
  const [models, setModels] = useState<AgentModel[]>([]);
  useEffect(() => {
    let active = true;
    loadBackend()
      .then((backend) => backend.call<AgentModel[]>({ method: "models" }))
      .then((found) => active && setModels(found))
      .catch(() => undefined);
    return () => {
      active = false;
    };
  }, []);
  return models;
}
