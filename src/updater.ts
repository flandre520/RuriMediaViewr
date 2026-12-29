import { Channel, invoke } from "@tauri-apps/api/core";
import { message } from "@tauri-apps/plugin-dialog";

export async function initUpdater() {
  const current = await invoke<string | null>("update_info");
  if (!current) return;
  document.getElementById("current-version")!.textContent = `v${current}`;
  const button = document.querySelector<HTMLButtonElement>("#update-btn")!;
  const label = button.querySelector("span")!;
  let available: string | null = null;
  let resetTimer: number | undefined;

  function show(text: string, busy = false) {
    window.clearTimeout(resetTimer);
    button.disabled = busy;
    button.classList.toggle("available", !!available && !busy);
    label.textContent = text;
  }

  async function check(manual: boolean) {
    show("正在检查…", true);
    try {
      available = await invoke<string | null>("check_update");
      if (available) {
        show(`更新至 v${available} 并重启`);
      } else if (manual) {
        show("已是最新版本");
        resetTimer = window.setTimeout(() => show("检查更新"), 3500);
      } else {
        show("检查更新");
      }
    } catch (error) {
      show("检查更新");
      if (manual) await message(String(error), { title: "检查更新失败", kind: "warning" });
    }
  }

  async function install(version: string) {
    show("正在下载…", true);
    const progress = new Channel<number>();
    progress.onmessage = (percent) => {
      show(percent === 100 ? "正在安装并重启…" : `正在下载 ${percent}%`, true);
    };
    try {
      await invoke("install_update", { version, progress });
    } catch (error) {
      available = null;
      show("检查更新");
      await message(String(error), { title: "更新失败", kind: "error" });
    }
  }

  button.hidden = false;
  button.addEventListener("click", () => available ? install(available) : check(true));
  await check(false);
}
