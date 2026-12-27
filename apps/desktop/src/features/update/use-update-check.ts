import { useEffect } from "react";

import { useUpdate } from "../../stores/update";

const CHECK_MS = 6 * 60 * 60 * 1000;

/** 打开应用时检查更新，之后每 6 小时检查一次。失败时不打扰用户，只在设置页显示。 */
export function useUpdateCheck() {
  const check = useUpdate((state) => state.check);
  useEffect(() => {
    void check();
    const timer = setInterval(() => void check(), CHECK_MS);
    return () => clearInterval(timer);
  }, [check]);
}
