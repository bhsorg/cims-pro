// useMonitoring.ts — Lightweight composable for classroom monitoring
// Event-driven: listens to Tauri events from Rust WS client, no polling

import { ref, onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { useSetupStore } from "../stores/setup";
import { useAuthStore } from "../stores/auth";

export interface ChatMessage {
  from: string;
  text: string;
  time: string;
  isOwn: boolean;
}

export interface ReceivedFile {
  filename: string;
  path: string;
  size: number;
  time: string;
}

export function useMonitoring() {
  const setupStore = useSetupStore();
  const authStore = useAuthStore();

  const wsStatus = ref<"connected" | "disconnected" | "connecting" | "reconnecting">("disconnected");
  const isTeacherSharing = ref(false);
  const teacherFrame = ref("");
  const chatMessages = ref<ChatMessage[]>([]);
  const receivedFiles = ref<ReceivedFile[]>([]);
  const adminAlert = ref<{ action: string; message: string } | null>(null);

  const unlisteners: UnlistenFn[] = [];

  function getTimeStr(): string {
    const now = new Date();
    return now.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  }

  async function startMonitoring() {
    if (!setupStore.isConfigured) return;

    const host = setupStore.wsHost || setupStore.mysqlHost || "127.0.0.1";
    const port = setupStore.wsPort || "9001";

    try {
      await invoke("start_monitoring", {
        wsHost: host,
        wsPort: port,
        pcName: setupStore.pcName,
        ipAddress: setupStore.ipAddress,
        machineCode: setupStore.machineCode,
      });
    } catch (err) {
      console.error("[useMonitoring] Failed to start:", err);
    }
  }

  async function stopMonitoring() {
    try {
      await invoke("stop_monitoring");
    } catch (err) {
      console.error("[useMonitoring] Failed to stop:", err);
    }
  }

  async function sendChat(text: string) {
    if (!text.trim()) return;
    try {
      await invoke("send_chat_to_host", { text });
      chatMessages.value.push({
        from: "You",
        text,
        time: getTimeStr(),
        isOwn: true,
      });
      // Keep only last 50 messages
      if (chatMessages.value.length > 50) {
        chatMessages.value = chatMessages.value.slice(-50);
      }
    } catch (err) {
      console.error("[useMonitoring] Chat send failed:", err);
    }
  }

  async function sendFile(filePath: string) {
    try {
      await invoke("send_file_to_host", { filePath });
    } catch (err) {
      console.error("[useMonitoring] File send failed:", err);
    }
  }

  async function setupListeners() {
    // WS connection status changes
    const u1 = await listen<{ status: string }>("ws:status-changed", (event) => {
      wsStatus.value = event.payload.status as typeof wsStatus.value;
    });
    unlisteners.push(u1);

    // Teacher's screen frame
    const u2 = await listen<{ data: string }>("ws:teacher-frame", (event) => {
      teacherFrame.value = event.payload.data;
    });
    unlisteners.push(u2);

    // Chat from teacher
    const u3 = await listen<{ from: string; text: string }>("ws:chat-received", (event) => {
      chatMessages.value.push({
        from: event.payload.from,
        text: event.payload.text,
        time: getTimeStr(),
        isOwn: false,
      });
      if (chatMessages.value.length > 50) {
        chatMessages.value = chatMessages.value.slice(-50);
      }
    });
    unlisteners.push(u3);

    // File from teacher
    const u4 = await listen<{ filename: string; path: string; size: number }>("ws:file-received", (event) => {
      receivedFiles.value.push({
        filename: event.payload.filename,
        path: event.payload.path,
        size: event.payload.size,
        time: getTimeStr(),
      });
    });
    unlisteners.push(u4);

    // Screen share start/stop
    const u5 = await listen("ws:screen-share-started", () => {
      isTeacherSharing.value = true;
    });
    unlisteners.push(u5);

    const u6 = await listen("ws:screen-share-stopped", () => {
      isTeacherSharing.value = false;
      teacherFrame.value = "";
    });
    unlisteners.push(u6);

    // Hub sync wake signal over WebSocket (9001)
    const u8 = await listen("sync:wake", async () => {
      if (setupStore.hubMode) {
        try {
          await invoke("trigger_cims_sync");
        } catch (err) {
          console.error("[useMonitoring] Hub sync wake failed:", err);
        }
      }
    });
    unlisteners.push(u8);

    // Admin commands
    const u7 = await listen<{ action: string; message: string }>("ws:admin-command", (event) => {
      adminAlert.value = event.payload;

      if (event.payload.action === "logout") {
        // Give UI a moment to show the alert, then logout
        setTimeout(async () => {
          if (authStore.user?.login_history_id) {
            const dbPathVal = setupStore.dbType === "sqlite"
              ? setupStore.sqlitePath
              : `mysql://${setupStore.mysqlUser}:${setupStore.mysqlPass}@${setupStore.mysqlHost}:${setupStore.mysqlPort}/${setupStore.mysqlDb}`;
            try {
              await invoke("logout", {
                dbType: setupStore.dbType,
                dbPath: dbPathVal,
                loginHistoryId: authStore.user.login_history_id,
              });
            } catch (err) {
              console.error("Failed to update logout history:", err);
            }
          }
          authStore.logout();
          stopMonitoring();
        }, 1500);
      }
    });
    unlisteners.push(u7);
  }

  onMounted(async () => {
    await setupListeners();
    if (setupStore.isClassConnectEnabled) {
      await startMonitoring();
    }
  });

  onUnmounted(() => {
    for (const unlisten of unlisteners) {
      unlisten();
    }
  });

  return {
    wsStatus,
    isTeacherSharing,
    teacherFrame,
    chatMessages,
    receivedFiles,
    adminAlert,
    sendChat,
    sendFile,
    stopMonitoring,
    startMonitoring,
  };
}
