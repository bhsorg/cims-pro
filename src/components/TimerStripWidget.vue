<script setup lang="ts">
import { ref, onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

const formatted = ref("--:--");
const remainingSeconds = ref<number | null>(null);
const showTimer = ref(false);
let unlistenTick: UnlistenFn | null = null;

function onStripMouseDown(event: MouseEvent) {
  if (event.button !== 0) return;
  const target = event.target as HTMLElement | null;
  if (target?.closest(".strip-btn")) return;
  void getCurrentWindow().startDragging().catch((err) => {
    console.error("Failed to start dragging timer strip:", err);
  });
}

async function restoreMain() {
  try {
    await invoke("restore_from_timer_strip");
  } catch (err) {
    console.error("Failed to restore main window:", err);
  }
}

onMounted(async () => {
  document.documentElement.style.backgroundColor = "transparent";
  document.body.style.backgroundColor = "transparent";
  unlistenTick = await listen<{ formatted: string; remainingSeconds: number | null; showTimer?: boolean }>(
    "lab:timer-tick",
    (event) => {
      formatted.value = event.payload.formatted || "--:--";
      remainingSeconds.value = event.payload.remainingSeconds;
      showTimer.value =
        event.payload.showTimer ??
        (event.payload.remainingSeconds !== null && Boolean(event.payload.formatted));
    }
  );
});

onUnmounted(() => {
  if (unlistenTick) unlistenTick();
});
</script>

<template>
  <div
    class="timer-strip"
    :class="{ 'timer-warning': showTimer && remainingSeconds !== null && remainingSeconds <= 300 }"
    data-tauri-drag-region
    @mousedown="onStripMouseDown"
  >
    <div v-if="showTimer" class="strip-left" data-tauri-drag-region>
      <v-icon
        size="13"
        data-tauri-drag-region
        :color="remainingSeconds !== null && remainingSeconds <= 300 ? 'error' : 'cyan'"
      >
        mdi-timer-outline
      </v-icon>
      <span class="strip-time" data-tauri-drag-region>{{ formatted }}</span>
    </div>
    <v-btn
      size="x-small"
      variant="flat"
      color="cyan-darken-2"
      class="strip-btn text-white"
      prepend-icon="mdi-window-restore"
      @click="restoreMain"
    >
      CIMS
    </v-btn>
  </div>
</template>

<style scoped>
.timer-strip {
  width: 100vw;
  height: 100vh;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 6px;
  background-color: rgba(15, 23, 42, 0.72);
  color: #ffffff;
  border: 1px solid rgba(34, 211, 238, 0.7);
  border-radius: 4px;
  box-sizing: border-box;
  user-select: none;
  cursor: grab;
}

.timer-strip:active {
  cursor: grabbing;
}

.timer-strip.timer-warning {
  border-color: #ef4444;
  background-color: rgba(42, 15, 20, 0.85);
}

.strip-left {
  display: flex;
  align-items: center;
  gap: 5px;
}

.strip-time {
  font-family: monospace;
  font-size: 12px;
  font-weight: 700;
  letter-spacing: 0.4px;
}

.strip-btn {
  text-transform: none;
  font-weight: 600;
  font-size: 10px !important;
  height: 18px !important;
  min-width: 0 !important;
  padding: 0 6px !important;
  cursor: pointer;
}
</style>
