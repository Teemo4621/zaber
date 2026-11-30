import { relaunch } from "@tauri-apps/plugin-process";
import { check, type Update } from "@tauri-apps/plugin-updater";

export type UpdateStatus = "idle" | "checking" | "none" | "available" | "downloading" | "error";

export const updater = $state<{ status: UpdateStatus; version: string; progress: number; error: string }>({
  status: "idle",
  version: "",
  progress: 0,
  error: "",
});

let pending: Update | null = null;

export async function checkForUpdate() {
  if (updater.status === "checking" || updater.status === "downloading") return pending;
  updater.status = "checking";
  try {
    pending = await check();
    updater.status = pending ? "available" : "none";
    updater.version = pending?.version ?? "";
  } catch (e) {
    updater.status = "error";
    updater.error = String(e);
  }
  return pending;
}

export async function installUpdate() {
  if (!pending || updater.status === "downloading") return;
  updater.status = "downloading";
  updater.progress = 0;
  let total = 0;
  let got = 0;
  try {
    await pending.downloadAndInstall((e) => {
      if (e.event === "Started") total = e.data.contentLength ?? 0;
      if (e.event === "Progress") got += e.data.chunkLength;
      updater.progress = total ? Math.min(100, Math.round((got / total) * 100)) : 0;
    });
    await relaunch();
  } catch (e) {
    updater.status = "error";
    updater.error = String(e);
  }
}

const DAY = 24 * 60 * 60_000;
export function watchUpdates(enabled: () => boolean, found: (version: string) => void) {
  const run = async () => {
    if (enabled() && (await checkForUpdate())) found(updater.version);
  };
  setTimeout(run, 30_000);
  setInterval(run, DAY);
}
