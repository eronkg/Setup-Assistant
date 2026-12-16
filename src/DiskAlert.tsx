import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Disk = { mount: string; total: number; free: number };

export default function DiskAlert() {
  const [full, setFull] = useState<Disk[]>([]);
  useEffect(() => {
    invoke<{ disks: Disk[] }>("hardware")
      .then((h) => setFull(h.disks.filter((d) => d.free / d.total < 0.1)))
      .catch((e) => console.warn("Não foi possível checar os discos:", e));
  }, []);
  return (
    <>
      {full.map((d) => (
        <p className="alert" role="alert" key={d.mount}>
          ⚠️ O disco {d.mount} está quase cheio: {(d.free / 1024 ** 3).toFixed(1).replace(".", ",")} GB livres.
        </p>
      ))}
    </>
  );
}
