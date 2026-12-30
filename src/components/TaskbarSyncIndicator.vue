<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

const props = defineProps<{
  wsStatus?: string;
  isDark: boolean;
}>();

interface HubSyncStatus {
  paired: boolean;
  hubUrl: string;
  lastSeq: number;
  lastSyncAt?: string | null;
}

const syncStatus = ref<HubSyncStatus | null>(null);
const syncing = ref(false);
const syncError = ref("");
let pollTimer: ReturnType<typeof setInterval> | null = null;
let unlistenSync: UnlistenFn | null = null;

const stateKind = computed<"syncing" | "synced" | "offline" | "standalone">(() => {
  if (syncing.value) return "syncing";
  if (!syncStatus.value?.paired) return "standalone";
  if (syncError.value) return "offline";
  return "synced";
});

const statusLabel = computed(() => {
  switch (stateKind.value) {
    case "syncing":
      return "Syncing";
    case "synced":
      return "Synced";
    case "offline":
      return "Sync Err";
    default:
      return "Local";
  }
});

const statusIcon = computed(() => {
  switch (stateKind.value) {
    case "syncing":
      return "mdi-sync";
    case "synced":
      return "mdi-cloud-check-outline";
    case "offline":
      return "mdi-cloud-alert-outline";
    default:
      return "mdi-cloud-off-outline";
  }
});

const statusColor = computed(() => {
  switch (stateKind.value) {
    case "syncing":
      return "info";
    case "synced":
      return "success";
    case "offline":
      return "error";
    default:
      return undefined;
  }
});

const tooltipText = computed(() => {
  if (!syncStatus.value?.paired) {
    return `Standalone DB | WS: ${props.wsStatus || "disconnected"}`;
  }
  const parts = [
    `Hub: ${syncStatus.value.hubUrl}`,
    `Seq: ${syncStatus.value.lastSeq}`,
    syncStatus.value.lastSyncAt ? `Last Sync: ${syncStatus.value.lastSyncAt}` : "Not synced yet",
    `WS: ${props.wsStatus || "disconnected"}`,
  ];
  if (syncError.value) parts.push(`Error: ${syncError.value}`);
  parts.push("Click to sync now");
  return parts.join(" | ");
});

let refreshInFlight = false;
async function refreshStatus() {
  if (refreshInFlight) return;
  refreshInFlight = true;
  try {
    syncStatus.value = await invoke<HubSyncStatus>("get_hub_sync_status");
  } catch (err) {
    console.error("Failed to fetch sync status:", err);
  } finally {
    refreshInFlight = false;
  }
}

async function triggerSync() {
  if (syncing.value || !syncStatus.value?.paired) return;
  syncing.value = true;
  syncError.value = "";
  try {
    await invoke("trigger_cims_sync");
    await refreshStatus();
  } catch (err: any) {
    syncError.value = typeof err === "string" ? err : "Hub unreachable";
  } finally {
    syncing.value = false;
  }
}

onMounted(async () => {
  await refreshStatus();
  pollTimer = setInterval(refreshStatus, 30_000);
  unlistenSync = await listen("sync:updated", () => {
    syncError.value = "";
    void refreshStatus();
  });
});

onUnmounted(() => {
  if (pollTimer) clearInterval(pollTimer);
  if (unlistenSync) unlistenSync();
});
</script>

<template>
  <span
    role="status"
    class="taskbar-sync-indicator"
    :class="isDark ? 'sync-dark' : 'sync-light'"
    :title="tooltipText"
    @click.stop="triggerSync"
  >
    <v-icon :icon="statusIcon" :color="statusColor" size="14" />
    <span class="sync-text">{{ statusLabel }}</span>
  </span>
</template>

<style scoped>
.taskbar-sync-indicator {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  height: 22px;
  padding: 0 5px;
  border-radius: 2px;
  font-size: 11px;
  font-weight: 500;
  cursor: pointer;
  background: transparent;
  white-space: nowrap;
  user-select: none;
}

.sync-dark {
  color: rgba(226, 232, 240, 0.82);
}

.sync-dark:hover {
  background: rgba(255, 255, 255, 0.08);
}

.sync-light {
  color: rgba(30, 41, 59, 0.85);
}

.sync-light:hover {
  background: rgba(0, 0, 0, 0.06);
}
</style>
