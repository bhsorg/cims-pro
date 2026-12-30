import { ref, computed, onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { emit } from "@tauri-apps/api/event";
import { useAuthStore } from "../stores/auth";
import { useSetupStore } from "../stores/setup";

/**
 * Manages the student's daily lab time countdown, 1-minute usage heartbeat,
 * and automatic topmost lock + logout when the daily limit expires.
 */
export function useLabTimer() {
  const authStore = useAuthStore();
  const setupStore = useSetupStore();

  const remainingSeconds = ref<number | null>(
    authStore.user?.role_id === 4
      ? (authStore.user?.remaining_lab_seconds ?? null)
      : null
  );
  const labWarning = ref<string>("");

  let countdownTimer: ReturnType<typeof setInterval> | null = null;
  let heartbeatTimer: ReturnType<typeof setTimeout> | null = null;
  let heartbeatInFlight = false;
  let expiredHandled = false;

  const formattedRemaining = computed(() => {
    if (remainingSeconds.value === null) return "";
    const total = Math.max(0, remainingSeconds.value);
    const hrs = Math.floor(total / 3600);
    const mins = Math.floor((total % 3600) / 60);
    const secs = total % 60;
    const pad = (n: number) => String(n).padStart(2, "0");
    return hrs > 0 ? `${pad(hrs)}:${pad(mins)}:${pad(secs)}` : `${pad(mins)}:${pad(secs)}`;
  });

  function getDbPath(): string {
    if (setupStore.dbType === "sqlite") {
      return setupStore.sqlitePath;
    }
    return `mysql://${setupStore.mysqlUser}:${setupStore.mysqlPass}@${setupStore.mysqlHost}:${setupStore.mysqlPort}/${setupStore.mysqlDb}`;
  }

  async function sendHeartbeat() {
    if (heartbeatInFlight) return;
    const lhId = authStore.user?.login_history_id;
    if (!lhId) return;
    heartbeatInFlight = true;
    try {
      await invoke("heartbeat_lab_usage", {
        dbType: setupStore.dbType,
        dbPath: getDbPath(),
        loginHistoryId: lhId,
      });
    } catch (err) {
      console.error("[useLabTimer] Heartbeat failed:", err);
    } finally {
      heartbeatInFlight = false;
    }
  }

  // 60s + up to 10s jitter, scheduled only after the previous run finishes,
  // so a slow DB cannot stack up overlapping heartbeat invokes on all PCs.
  function scheduleHeartbeat() {
    heartbeatTimer = setTimeout(() => {
      void sendHeartbeat().then(() => {
        if (!expiredHandled) scheduleHeartbeat();
      });
    }, 60_000 + Math.floor(Math.random() * 10_000));
  }

  async function handleTimeExpired() {
    if (expiredHandled) return;
    expiredHandled = true;

    if (countdownTimer) clearInterval(countdownTimer);
    if (heartbeatTimer) clearTimeout(heartbeatTimer);

    const lhId = authStore.user?.login_history_id;
    if (lhId) {
      try {
        await invoke("logout", {
          dbType: setupStore.dbType,
          dbPath: getDbPath(),
          loginHistoryId: lhId,
        });
      } catch (err) {
        console.error("[useLabTimer] Logout on expiry failed:", err);
      }
    }

    try {
      await invoke("enforce_topmost_lock");
    } catch (err) {
      console.error("[useLabTimer] Topmost lock failed:", err);
    }

    authStore.logout();
  }

  onMounted(() => {
    if (authStore.user?.login_history_id) {
      scheduleHeartbeat();
    }

    if (authStore.user?.role_id !== 4) {
      void emit("lab:timer-tick", {
        formatted: "",
        remainingSeconds: null,
        showTimer: false,
      });
      return;
    }

    if (remainingSeconds.value !== null) {
      if (remainingSeconds.value <= 0) {
        void handleTimeExpired();
        return;
      }
      void emit("lab:timer-tick", {
        formatted: formattedRemaining.value || "Active",
        remainingSeconds: remainingSeconds.value,
        showTimer: true,
      });

      countdownTimer = setInterval(() => {
        if (remainingSeconds.value === null) return;
        remainingSeconds.value -= 1;

        void emit("lab:timer-tick", {
          formatted: formattedRemaining.value,
          remainingSeconds: remainingSeconds.value,
          showTimer: true,
        });

        if (remainingSeconds.value === 300) {
          labWarning.value = "5 minutes remaining in your daily lab session. Please save your work.";
        } else if (remainingSeconds.value === 60) {
          labWarning.value = "1 minute remaining! Your session will lock automatically.";
        } else if (remainingSeconds.value <= 0) {
          remainingSeconds.value = 0;
          void handleTimeExpired();
        }
      }, 1000);
    }
  });

  onUnmounted(() => {
    if (countdownTimer) clearInterval(countdownTimer);
    if (heartbeatTimer) clearTimeout(heartbeatTimer);
  });

  return {
    remainingSeconds,
    formattedRemaining,
    labWarning,
  };
}
