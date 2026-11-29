import { ref } from "vue";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";

export function useAppUpdater() {
  const updateAvailable = ref(false);
  const updateVersion = ref("");
  const updateNotes = ref("");
  const downloading = ref(false);
  const downloadProgress = ref(0);
  const updateError = ref("");

  let pendingUpdate: Update | null = null;

  async function checkForUpdate() {
    if (import.meta.env.DEV) return;
    try {
      const update = await check();
      if (update) {
        pendingUpdate = update;
        updateVersion.value = update.version;
        updateNotes.value = update.body || "New version available.";
        updateAvailable.value = true;
      }
    } catch (err) {
      console.warn("[Updater] Update check skipped/failed:", err);
    }
  }

  async function installUpdate() {
    if (!pendingUpdate || downloading.value) return;
    downloading.value = true;
    updateError.value = "";
    downloadProgress.value = 0;

    let downloaded = 0;
    let total = 0;
    try {
      await pendingUpdate.downloadAndInstall((event) => {
        if (event.event === "Started") {
          total = event.data.contentLength || 0;
        } else if (event.event === "Progress") {
          downloaded += event.data.chunkLength;
          if (total > 0) {
            downloadProgress.value = Math.min(100, Math.round((downloaded / total) * 100));
          }
        } else if (event.event === "Finished") {
          downloadProgress.value = 100;
        }
      });
      await relaunch();
    } catch (err) {
      updateError.value = typeof err === "string" ? err : "Failed to install update.";
      downloading.value = false;
    }
  }

  return {
    updateAvailable,
    updateVersion,
    updateNotes,
    downloading,
    downloadProgress,
    updateError,
    checkForUpdate,
    installUpdate,
  };
}
