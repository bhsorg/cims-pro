<script setup lang="ts">
import { ref, computed, watch, onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { useAuthStore } from "./stores/auth";
import { useSetupStore } from "./stores/setup";
import { useSystemSettings } from "./composables/useSystemSettings";
import { useAppUpdater } from "./composables/useAppUpdater";

// Views
import SplashScreen from "./views/setup/SplashScreen.vue";
import SetupScreen from "./views/setup/SetupScreen.vue";
import CimsLogin from "./views/cims/CimsLogin.vue";
import CimsDesktop from "./views/cims/CimsDesktop.vue";
import WindowsLogin from "./views/windows/WindowsLogin.vue";
import WindowsDesktop from "./views/windows/WindowsDesktop.vue";



const authStore = useAuthStore();
const setupStore = useSetupStore();

const isAuthenticated = computed(() => authStore.isAuthenticated);
const isConfigured = computed(() => setupStore.isConfigured);
const isWindowsUi = computed(() => setupStore.uiMode === "windows");

const isSplashActive = ref(true);
const isDevMode = import.meta.env.DEV;
const {
  updateAvailable,
  updateVersion,
  updateNotes,
  downloading,
  downloadProgress,
  updateError,
  checkForUpdate,
  installUpdate,
} = useAppUpdater();
let unlistenUiMode: UnlistenFn | null = null;
let unlistenSyncWake: UnlistenFn | null = null;

async function syncHubUiState() {
  if (!setupStore.hubMode) return;
  try {
    await invoke("trigger_cims_sync");
  } catch {
    // ignore transient sync errors
  }
  try {
    const cfg = await invoke<{ uiMode?: string }>("get_hub_sync_status");
    if (cfg?.uiMode === "windows" || cfg?.uiMode === "cims") {
      setupStore.uiMode = cfg.uiMode;
    }
  } catch {
    // ignore if not paired yet
  }
}

watch(isConfigured, (configured) => {
  if (configured && setupStore.hubMode) {
    void syncHubUiState();
  }
});

onMounted(async () => {
  await syncHubUiState();
  void checkForUpdate();
  unlistenUiMode = await listen<{ uiMode?: string }>("sync:ui-mode", (event) => {
    const mode = event.payload?.uiMode;
    if (mode === "windows" || mode === "cims") {
      setupStore.uiMode = mode;
    }
  });
  unlistenSyncWake = await listen("sync:wake", async () => {
    if (setupStore.hubMode) {
      try {
        await invoke("trigger_cims_sync");
      } catch {
        // ignore transient sync errors
      }
    }
  });
});

onUnmounted(() => {
  if (unlistenUiMode) unlistenUiMode();
  if (unlistenSyncWake) unlistenSyncWake();
});

// Initialize global theme & brightness settings
useSystemSettings();

// Keep app topmost, fullscreen, and block OS exit keys until a student/teacher logs in
watch(
  [isSplashActive, isConfigured, isAuthenticated],
  ([splash, configured, authenticated]) => {
    const shouldLock = !splash && configured && !authenticated;
    invoke("set_kiosk_lock", { locked: shouldLock }).catch((err) => {
      console.error("Failed to update kiosk lock:", err);
    });
    const isTeacher = authenticated && authStore.user?.role_id === 2;
    invoke("set_task_manager_lock", { disabled: !isTeacher }).catch((err) => {
      console.error("Failed to update task manager lock:", err);
    });
  },
  { immediate: true }
);

function handleSplashFinished() {
  isSplashActive.value = false;
}

function handleSetupCompleted() {
  console.log("First-time setup completed successfully");
}

function handleLoginSuccess() {
  console.log("Login successful");
}
</script>

<template>
  <v-app :class="{ 'dev-selectable': isDevMode }">
    <!-- Splash Screen -->
    <SplashScreen v-if="isSplashActive" @finished="handleSplashFinished" />

    <!-- First-Time Setup Screen -->
    <SetupScreen v-else-if="!isConfigured" @setup-completed="handleSetupCompleted" />

    <!-- Login Screen -->
    <template v-else-if="!isAuthenticated">
      <WindowsLogin v-if="isWindowsUi" @login-success="handleLoginSuccess" />
      <CimsLogin v-else @login-success="handleLoginSuccess" />
    </template>

    <!-- Desktop Screen -->
    <template v-else>
      <WindowsDesktop v-if="isWindowsUi" />
      <CimsDesktop v-else />
    </template>

    <!-- Auto-Updater Dialog -->
    <v-dialog v-model="updateAvailable" max-width="440" persistent no-click-animation transition="none">
      <v-card class="pa-4" border>
        <v-card-title class="text-subtitle-1 font-weight-bold d-flex align-center pa-0 mb-2">
          <v-icon color="cyan" size="20" class="mr-2">mdi-update</v-icon>
          Update Available (v{{ updateVersion }})
        </v-card-title>
        <v-card-text class="pa-0 mb-3">
          <div class="text-caption mb-2" style="white-space: pre-line; max-height: 150px; overflow-y: auto;">
            {{ updateNotes }}
          </div>
          <v-progress-linear
            v-if="downloading"
            :model-value="downloadProgress"
            color="cyan"
            height="8"
            class="mt-2"
          />
          <div v-if="updateError" class="text-caption text-error mt-2">{{ updateError }}</div>
        </v-card-text>
        <v-card-actions class="pa-0 d-flex justify-space-between">
          <v-btn
            variant="flat"
            color="grey-darken-1"
            size="small"
            prepend-icon="mdi-close"
            :disabled="downloading"
            @click="updateAvailable = false"
          >
            Later
          </v-btn>
          <v-btn
            variant="flat"
            color="cyan-darken-1"
            size="small"
            prepend-icon="mdi-download"
            :loading="downloading"
            @click="installUpdate"
          >
            Update &amp; Restart
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>
  </v-app>
</template>

<style>
html,
body {
  margin: 0;
  overflow: hidden !important;
  -ms-overflow-style: none;
  /* IE and Edge */
  scrollbar-width: none;
  /* Firefox */
}

/* Hide scrollbar for Chrome, Safari and Opera */
::-webkit-scrollbar {
  display: none;
}

.dev-selectable,
.dev-selectable * {
  user-select: text !important;
}
</style>
