import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

type WindowAction = "close" | "minimize" | "toggleMaximize";

export async function runWindowAction(action: WindowAction) {
  if (!isTauri()) {
    return;
  }

  const appWindow = getCurrentWindow();
  await appWindow[action]();
}

