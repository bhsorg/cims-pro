<script setup lang="ts">
import { ref, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useErrorReporter } from "../composables/useErrorReporter";
import { useSetupStore } from "../stores/setup";
import { useSystemSettings } from "../composables/useSystemSettings";

const { isOpen, activeReport } = useErrorReporter();
const setupStore = useSetupStore();
const { isDark } = useSystemSettings();

const userNote = ref("");
const isSending = ref(false);
const statusMessage = ref("");
const statusType = ref<"success" | "error" | "info">("info");

const formattedReportText = computed(() => {
  const r = activeReport.value;
  if (!r) return "";
  return [
    `App: CIMS Pro`,
    `Type: ${r.reportType}`,
    `PC: ${setupStore.pcName || "Unknown"}`,
    `Screen: ${r.screen}`,
    `Time: ${r.occurredAt}`,
    `Error: ${r.errorMessage}`,
    userNote.value.trim() ? `User Note: ${userNote.value.trim()}` : "",
    r.stackTrace ? `\nStack Trace:\n${r.stackTrace}` : "",
  ]
    .filter(Boolean)
    .join("\n");
});

async function handleClose() {
  if (activeReport.value?.reportType === "crash") {
    try {
      await invoke("dismiss_pending_crash_report");
    } catch {
      // ignore
    }
  }
  userNote.value = "";
  statusMessage.value = "";
  isOpen.value = false;
}

async function handleCopy() {
  try {
    await navigator.clipboard.writeText(formattedReportText.value);
    statusType.value = "info";
    statusMessage.value = "Report copied to clipboard.";
  } catch {
    statusType.value = "error";
    statusMessage.value = "Could not copy to clipboard.";
  }
}

async function handleSaveFile() {
  try {
    const path = await invoke<string>("save_crash_report_file", {
      content: formattedReportText.value,
    });
    statusType.value = "success";
    statusMessage.value = `Saved report to: ${path}`;
  } catch (err: any) {
    statusType.value = "error";
    statusMessage.value = typeof err === "string" ? err : err?.message || "Failed to save report.";
  }
}

async function handleSend() {
  const r = activeReport.value;
  if (!r) return;

  isSending.value = true;
  statusMessage.value = "";
  try {
    const baseUrl = (import.meta.env.VITE_API_BASE_URL || "")
      .trim()
      .replace(/\/+$/, "")
      .replace(/\/api$/i, "");
    const endpointUrl =
      (import.meta.env.VITE_CRASH_REPORT_URL || "").trim() ||
      (baseUrl ? `${baseUrl}/api/crash-reports` : "");
    const apiToken = (
      import.meta.env.VITE_CRASH_REPORT_TOKEN ||
      import.meta.env.VITE_API_TOKEN ||
      ""
    ).trim();
    const msg = await invoke<string>("submit_crash_report", {
      report: {
        reportType: r.reportType,
        errorMessage: r.errorMessage,
        stackTrace: r.stackTrace,
        screen: r.screen,
        userNote: userNote.value.trim(),
        occurredAt: r.occurredAt,
        pcName: setupStore.pcName || null,
        endpointUrl: endpointUrl || null,
        apiToken: apiToken || null,
      },
    });
    statusType.value = "success";
    statusMessage.value = msg;
    setTimeout(() => {
      void handleClose();
    }, 1200);
  } catch (err: any) {
    statusType.value = "error";
    statusMessage.value =
      typeof err === "string" ? err : err?.message || "Failed to send report to server.";
  } finally {
    isSending.value = false;
  }
}
</script>

<template>
  <v-dialog v-model="isOpen" max-width="520" persistent>
    <v-card class="report-card" :class="{ 'light-theme': !isDark }" border>
      <div class="d-flex align-center justify-space-between px-4 py-3 report-header">
        <div class="d-flex align-center">
          <v-icon color="error" size="20" class="mr-2">mdi-alert-circle-outline</v-icon>
          <span class="font-weight-bold text-subtitle-2">
            {{ activeReport?.reportType === 'crash' ? 'Previous Crash Detected' : 'Error / Issue Report' }}
          </span>
        </div>
        <v-btn icon variant="text" size="x-small" @click="handleClose" aria-label="Close">
          <v-icon size="18">mdi-close</v-icon>
        </v-btn>
      </div>

      <v-card-text class="px-4 py-3">
        <v-alert
          v-if="statusMessage"
          :type="statusType"
          :text="statusMessage"
          variant="flat"
          density="compact"
          class="mb-3 text-caption"
        />

        <div class="text-caption mb-1 opacity-75">Error Details</div>
        <div class="error-box pa-2 mb-3 text-caption">
          {{ activeReport?.errorMessage }}
        </div>

        <v-textarea
          v-model="userNote"
          label="What were you doing? (Optional)"
          placeholder="Describe what happened..."
          variant="outlined"
          density="compact"
          rows="2"
          hide-details
        />
      </v-card-text>

      <div class="d-flex align-center justify-space-between px-4 py-2 report-footer">
        <div class="d-flex align-center">
          <v-btn
            variant="outlined"
            size="small"
            prepend-icon="mdi-content-copy"
            class="mr-2 text-none"
            @click="handleCopy"
          >
            Copy
          </v-btn>
          <v-btn
            variant="outlined"
            size="small"
            prepend-icon="mdi-file-download-outline"
            class="text-none"
            @click="handleSaveFile"
          >
            Save File
          </v-btn>
        </div>
        <div class="d-flex align-center">
          <v-btn
            variant="text"
            size="small"
            class="mr-1 text-none"
            @click="handleClose"
          >
            Dismiss
          </v-btn>
          <v-btn
            color="cyan-darken-1"
            variant="flat"
            size="small"
            prepend-icon="mdi-send"
            class="text-white text-none"
            :loading="isSending"
            @click="handleSend"
          >
            Send Report
          </v-btn>
        </div>
      </div>
    </v-card>
  </v-dialog>
</template>

<style scoped>
.report-card {
  background-color: #131c31 !important;
  border-color: rgba(239, 68, 68, 0.35) !important;
  border-radius: 8px !important;
  color: #e2e8f0;
}

.report-card.light-theme {
  background-color: #ffffff !important;
  border-color: rgba(0, 0, 0, 0.14) !important;
  color: #1e293b;
}

.report-header {
  border-bottom: 1px solid rgba(255, 255, 255, 0.1);
}

.report-card.light-theme .report-header {
  border-bottom: 1px solid rgba(0, 0, 0, 0.1);
}

.report-footer {
  border-top: 1px solid rgba(255, 255, 255, 0.1);
}

.report-card.light-theme .report-footer {
  border-top: 1px solid rgba(0, 0, 0, 0.1);
}

.error-box {
  background-color: rgba(239, 68, 68, 0.1);
  border: 1px solid rgba(239, 68, 68, 0.25);
  border-radius: 6px;
  max-height: 110px;
  overflow-y: auto;
  word-break: break-word;
  font-family: Consolas, monospace;
}
</style>
