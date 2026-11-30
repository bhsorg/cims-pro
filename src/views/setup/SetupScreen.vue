<script setup lang="ts">
import { ref, onMounted } from "vue";
import { useSetupStore } from "../../stores/setup";
import { useSystemSettings } from "../../composables/useSystemSettings";
import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import ExitPasswordDialog from "../../components/ExitPasswordDialog.vue";

const showExitDialog = ref(false);

const setupStore = useSetupStore();
const { isDark } = useSystemSettings();
const emit = defineEmits(["setup-completed"]);

// Navigation Tab State (1 = Database Setup, 2 = Terminal Setup)
const tab = ref(1);
const isDbConnected = ref(false);
const isConnecting = ref(false);
const connectionError = ref("");
const connectionSuccess = ref("");

// Form Fields (pre-fill from setupStore when reconfiguring)
const engineMode = ref<"auto" | "hub" | "sqlite" | "mysql">(
  setupStore.hubMode ? "hub" : (setupStore.dbType || "hub")
);

async function onModeChange(val: string) {
  isDbConnected.value = false;
  connectionSuccess.value = "";
  connectionError.value = "";
  if (val !== "auto") return;

  isConnecting.value = true;
  try {
    const detected = await invoke<{
      found: boolean;
      dbType?: string;
      sqlitePath?: string;
      mysqlHost?: string;
      mysqlPort?: string;
      mysqlUser?: string;
      mysqlPass?: string;
      mysqlDb?: string;
      wsHost?: string;
      wsPort?: string;
    }>("detect_local_ims_config");

    if (!detected.found) {
      connectionError.value =
        "IMS Pro configuration not found on this PC. Please select Hub Sync, SQLite, or MySQL manually.";
      isConnecting.value = false;
      return;
    }

    if (detected.dbType === "mysql") {
      engineMode.value = "mysql";
      dbType.value = "mysql";
      mysqlHost.value = detected.mysqlHost || "localhost";
      mysqlPort.value = detected.mysqlPort || "3306";
      mysqlUser.value = detected.mysqlUser || "root";
      mysqlPass.value = detected.mysqlPass || "";
      mysqlDb.value = detected.mysqlDb || "ims_pro_db";
    } else {
      engineMode.value = "sqlite";
      dbType.value = "sqlite";
      sqlitePath.value = detected.sqlitePath || "";
    }

    if (!wsHost.value.trim()) wsHost.value = detected.wsHost || "127.0.0.1";
    if (!wsPort.value.trim()) wsPort.value = detected.wsPort || "9001";

    isConnecting.value = false;
    await testConnection();
  } catch (err: any) {
    connectionError.value =
      typeof err === "string" ? err : err?.message || "Auto-detect failed.";
    isConnecting.value = false;
  }
}
const dbType = ref<"sqlite" | "mysql">(setupStore.dbType || "sqlite");
const hubUrl = ref(setupStore.hubUrl || "http://127.0.0.1:8356");
const shopCode = ref(setupStore.shopCode || "");
const sqlitePath = ref(setupStore.sqlitePath || "");
const mysqlHost = ref(setupStore.mysqlHost || "localhost");
const mysqlPort = ref(setupStore.mysqlPort || "3306");
const mysqlUser = ref(setupStore.mysqlUser || "root");
const mysqlPass = ref(setupStore.mysqlPass || "");
const mysqlDb = ref(setupStore.mysqlDb || "ims_pro_db");

const pcName = ref(setupStore.pcName || "");
const ipAddress = ref(setupStore.ipAddress || "");
const machineNo = ref(setupStore.machineNo || "");
const machineCode = ref(setupStore.machineCode || "");
const wsHost = ref(setupStore.wsHost || "");
const wsPort = ref(setupStore.wsPort || "9001");
const detectedSession = ref<{
  isThinSession: boolean;
  sessionName: string;
  loggedUser: string;
} | null>(null);

onMounted(async () => {
  try {
    const sysInfo = await invoke<{
      pc_name: string;
      ip_address: string;
      logged_user: string;
      session_name?: string;
      is_thin_session?: boolean;
      suggested_pc_name?: string;
    }>("get_system_info");
    if (sysInfo) {
      detectedSession.value = {
        isThinSession: Boolean(sysInfo.is_thin_session),
        sessionName: sysInfo.session_name || "Console",
        loggedUser: sysInfo.logged_user || "",
      };
      if (!pcName.value) pcName.value = sysInfo.suggested_pc_name || sysInfo.pc_name;
      if (!ipAddress.value) ipAddress.value = sysInfo.ip_address;
    }
  } catch (err) {
    console.error("Failed to auto-fill system info:", err);
  }

  // Auto-load machine-wide shared DB config (for thin clients / multi-user host) and skip Step 1
  if (!setupStore.isConfigured) {
    try {
      const shared = await invoke<{
        engineMode: "hub" | "sqlite" | "mysql";
        dbType: "sqlite" | "mysql";
        hubMode: boolean;
        hubUrl: string;
        shopCode: string;
        sqlitePath: string;
        mysqlHost: string;
        mysqlPort: string;
        mysqlUser: string;
        mysqlPass: string;
        mysqlDb: string;
        wsHost: string;
        wsPort: string;
      } | null>("get_shared_db_config");
      if (shared) {
        engineMode.value = shared.engineMode || (shared.hubMode ? "hub" : shared.dbType);
        dbType.value = shared.dbType || "sqlite";
        hubUrl.value = shared.hubUrl || hubUrl.value;
        shopCode.value = shared.shopCode || "";
        sqlitePath.value = shared.sqlitePath || "";
        mysqlHost.value = shared.mysqlHost || "localhost";
        mysqlPort.value = shared.mysqlPort || "3306";
        mysqlUser.value = shared.mysqlUser || "root";
        mysqlPass.value = shared.mysqlPass || "";
        mysqlDb.value = shared.mysqlDb || "ims_pro_db";
        if (!wsHost.value.trim() && shared.wsHost) wsHost.value = shared.wsHost;
        if (!wsPort.value.trim() && shared.wsPort) wsPort.value = shared.wsPort;
        isDbConnected.value = true;
        connectionSuccess.value =
          "Shared database configuration loaded automatically. Complete Terminal Setup to continue.";
        tab.value = 2;
      }
    } catch (err) {
      console.error("Failed to load shared DB config:", err);
    }
  }
});

async function pickSqliteFile() {
  try {
    const selected = await open({
      multiple: false,
      directory: false,
      filters: [{ name: "SQLite Database", extensions: ["sqlite", "db", "sqlite3"] }],
    });
    if (typeof selected === "string" && selected) {
      sqlitePath.value = selected;
      errors.value.sqlitePath = "";
      isDbConnected.value = false;
      connectionSuccess.value = "";
      connectionError.value = "";
    }
  } catch (err) {
    console.error("Failed to open SQLite file picker:", err);
  }
}

async function createNewSqliteFile() {
  try {
    const selected = await save({
      defaultPath: "cims_local.sqlite",
      filters: [{ name: "SQLite Database", extensions: ["sqlite", "db", "sqlite3"] }],
    });
    if (typeof selected === "string" && selected) {
      sqlitePath.value = selected;
      errors.value.sqlitePath = "";
      isDbConnected.value = false;
      connectionSuccess.value = "";
      connectionError.value = "";
    }
  } catch (err) {
    console.error("Failed to create SQLite file path:", err);
  }
}

// Validation Errors
const errors = ref({
  hubUrl: "",
  shopCode: "",
  sqlitePath: "",
  mysqlHost: "",
  mysqlPort: "",
  mysqlUser: "",
  mysqlDb: "",
  pcName: "",
  ipAddress: "",
  machineNo: "",
  machineCode: "",
  wsHost: "",
  wsPort: "",
});

// Validate Database Tab inputs
function validateDbForm(): boolean {
  let isValid = true;
  errors.value.hubUrl = "";
  errors.value.shopCode = "";
  errors.value.sqlitePath = "";
  errors.value.mysqlHost = "";
  errors.value.mysqlPort = "";
  errors.value.mysqlUser = "";
  errors.value.mysqlDb = "";

  if (engineMode.value === "hub") {
    if (!hubUrl.value.trim()) {
      errors.value.hubUrl = "Hub URL is required (e.g. http://192.168.1.10:8356)";
      isValid = false;
    }
    if (!shopCode.value.trim()) {
      errors.value.shopCode = "Shop Code is required";
      isValid = false;
    }
  } else if (engineMode.value === "sqlite") {
    if (!sqlitePath.value.trim()) {
      errors.value.sqlitePath = "SQLite path is required";
      isValid = false;
    }
  } else {
    if (!mysqlHost.value.trim()) {
      errors.value.mysqlHost = "MySQL host is required";
      isValid = false;
    }
    if (!mysqlPort.value.trim() || isNaN(Number(mysqlPort.value))) {
      errors.value.mysqlPort = "Valid port is required";
      isValid = false;
    }
    if (!mysqlUser.value.trim()) {
      errors.value.mysqlUser = "MySQL user is required";
      isValid = false;
    }
    if (!mysqlDb.value.trim()) {
      errors.value.mysqlDb = "Database name is required";
      isValid = false;
    }
  }
  return isValid;
}

// Validate Terminal Tab inputs
function validateTerminalForm(): boolean {
  let isValid = true;
  errors.value.pcName = "";
  errors.value.ipAddress = "";
  errors.value.machineNo = "";
  errors.value.machineCode = "";

  if (!pcName.value.trim()) {
    errors.value.pcName = "PC Name is required";
    isValid = false;
  }

  const ipv4Regex = /^((25[0-5]|(2[0-4]|1\d|[1-9]|)\d)\.?\b){4}$/;
  if (!ipAddress.value.trim()) {
    errors.value.ipAddress = "IP Address is required";
    isValid = false;
  } else if (!ipv4Regex.test(ipAddress.value.trim())) {
    errors.value.ipAddress = "Invalid IP Address format";
    isValid = false;
  }

  if (!machineNo.value.trim()) {
    errors.value.machineNo = "Machine number is required";
    isValid = false;
  }
  if (!machineCode.value.trim()) {
    errors.value.machineCode = "Machine code is required";
    isValid = false;
  }
  if (!wsHost.value.trim()) {
    errors.value.wsHost = "Server IP is required";
    isValid = false;
  }
  if (!wsPort.value.trim() || isNaN(Number(wsPort.value))) {
    errors.value.wsPort = "Valid port is required";
    isValid = false;
  }

  return isValid;
}

// Test Connection Action (Tab 1)
async function testConnection() {
  if (!validateDbForm()) return;

  isConnecting.value = true;
  connectionError.value = "";
  connectionSuccess.value = "";
  isDbConnected.value = false;

  try {
    if (engineMode.value === "hub") {
      await invoke("test_hub_connection", { hubUrl: hubUrl.value.trim() });
      const mHash = machineCode.value.trim() || `${pcName.value || "cims"}-${ipAddress.value || "pc"}`;
      const cfg = await invoke<{ dbPath: string; hubUrl: string }>("pair_with_hub", {
        hubUrl: hubUrl.value.trim(),
        shopCode: shopCode.value.trim(),
        machineHash: mHash,
        deviceName: pcName.value.trim() || "CIMS Student PC",
      });
      dbType.value = "sqlite";
      sqlitePath.value = cfg.dbPath;
      try {
        const parsed = new URL(cfg.hubUrl);
        if (!wsHost.value.trim()) {
          wsHost.value = parsed.hostname;
        }
      } catch {
        // ignore URL parse error
      }
      connectionSuccess.value = "Paired with IMS Hub and synced initial student data!";
    } else if (engineMode.value === "sqlite") {
      dbType.value = "sqlite";
      await invoke("test_sqlite_connection", { path: sqlitePath.value });
      connectionSuccess.value = "Database connection verified successfully!";
    } else {
      dbType.value = "mysql";
      const mysqlUrl = `mysql://${mysqlUser.value}:${mysqlPass.value}@${mysqlHost.value}:${mysqlPort.value}/${mysqlDb.value}`;
      await invoke("test_mysql_connection", { url: mysqlUrl });
      connectionSuccess.value = "Database connection verified successfully!";
    }

    isDbConnected.value = true;

    // Persist machine-wide shared DB config so thin clients skip Step 1
    try {
      await invoke("save_shared_db_config", {
        config: {
          engineMode: engineMode.value === "auto" ? dbType.value : engineMode.value,
          dbType: dbType.value,
          hubMode: engineMode.value === "hub",
          hubUrl: hubUrl.value.trim(),
          shopCode: shopCode.value.trim(),
          sqlitePath: sqlitePath.value,
          mysqlHost: mysqlHost.value,
          mysqlPort: mysqlPort.value,
          mysqlUser: mysqlUser.value,
          mysqlPass: mysqlPass.value,
          mysqlDb: mysqlDb.value,
          wsHost: wsHost.value.trim(),
          wsPort: wsPort.value.trim() || "9001",
        },
      });
    } catch (err) {
      console.warn("Failed to save shared DB config:", err);
    }
    
    // Auto-advance to Terminal Setup tab after a short delay
    setTimeout(() => {
      tab.value = 2;
    }, 1200);
  } catch (err: any) {
    connectionError.value = typeof err === "string" ? err : err.message || "Failed to establish database connection.";
    isDbConnected.value = false;
  } finally {
    isConnecting.value = false;
  }
}

const isSaving = ref(false);

async function handleSave() {
  if (!validateTerminalForm()) return;

  isSaving.value = true;
  connectionError.value = "";
  connectionSuccess.value = "";

  try {
    let dbPathOrUrl = "";
    if (dbType.value === "sqlite") {
      dbPathOrUrl = sqlitePath.value;
    } else {
      dbPathOrUrl = `mysql://${mysqlUser.value}:${mysqlPass.value}@${mysqlHost.value}:${mysqlPort.value}/${mysqlDb.value}`;
    }

    const isRegistered = await invoke<boolean>("verify_terminal", {
      dbType: dbType.value,
      dbPath: dbPathOrUrl,
      pcName: pcName.value,
      ipAddress: ipAddress.value,
      machineNo: parseInt(machineNo.value),
      machineCode: machineCode.value,
    });

    if (!isRegistered) {
      connectionError.value = "This PC / Terminal is not registered or approved in the 'client_pcs' table of the database. Please verify your PC Name, IP, Machine No, and Machine Code, or register it first in the Admin Panel.";
      return;
    }

    // Also update shared DB config with final wsHost/wsPort
    try {
      await invoke("save_shared_db_config", {
        config: {
          engineMode: engineMode.value === "auto" ? dbType.value : engineMode.value,
          dbType: dbType.value,
          hubMode: engineMode.value === "hub",
          hubUrl: hubUrl.value.trim(),
          shopCode: shopCode.value.trim(),
          sqlitePath: sqlitePath.value,
          mysqlHost: mysqlHost.value,
          mysqlPort: mysqlPort.value,
          mysqlUser: mysqlUser.value,
          mysqlPass: mysqlPass.value,
          mysqlDb: mysqlDb.value,
          wsHost: wsHost.value.trim(),
          wsPort: wsPort.value.trim() || "9001",
        },
      });
    } catch (err) {
      console.warn("Failed to update shared DB config:", err);
    }

    // Success! Save configuration in setup store
    setupStore.saveSetup({
      dbType: dbType.value,
      hubMode: engineMode.value === "hub",
      hubUrl: hubUrl.value.trim(),
      shopCode: shopCode.value.trim(),
      sqlitePath: sqlitePath.value,
      mysqlHost: mysqlHost.value,
      mysqlPort: mysqlPort.value,
      mysqlUser: mysqlUser.value,
      mysqlPass: mysqlPass.value,
      mysqlDb: mysqlDb.value,
      pcName: pcName.value,
      ipAddress: ipAddress.value,
      machineNo: machineNo.value,
      machineCode: machineCode.value,
      wsHost: wsHost.value,
      wsPort: wsPort.value,
    });
    emit("setup-completed");
  } catch (err: any) {
    connectionError.value = typeof err === "string" ? err : err.message || "Failed to verify terminal configuration against the database.";
  } finally {
    isSaving.value = false;
  }
}

function handleReset() {
  sqlitePath.value = "";
  mysqlHost.value = "localhost";
  mysqlPort.value = "3307";
  mysqlUser.value = "root";
  mysqlPass.value = "";
  mysqlDb.value = "ims_pro_db";
  isDbConnected.value = false;
  connectionError.value = "";
  connectionSuccess.value = "";

  errors.value = {
    hubUrl: "",
    shopCode: "",
    sqlitePath: "",
    mysqlHost: "",
    mysqlPort: "",
    mysqlUser: "",
    mysqlDb: "",
    pcName: "",
    ipAddress: "",
    machineNo: "",
    machineCode: "",
    wsHost: "",
    wsPort: "",
  };
}
</script>

<template>
  <div class="setup-container" :class="{ 'light-theme': !isDark }">
    <v-card class="setup-card pa-4" elevation="2" border>
      <div class="d-flex align-center justify-space-between mb-2">
        <div style="width: 32px;" />
        <div class="text-center">
          <h3 class="setup-title">First-Time Setup</h3>
          <p class="setup-subtitle mb-0">Configure connection &amp; PC identifiers</p>
        </div>
        <v-btn icon variant="text" size="small" color="error" title="Exit CIMS Pro" aria-label="Exit CIMS Pro"
          @click="showExitDialog = true">
          <v-icon size="20">mdi-power</v-icon>
        </v-btn>
      </div>

      <!-- Tabs Navigation -->
      <v-tabs v-model="tab" align-tabs="center" density="compact" color="cyan" class="mb-3 theme-tabs">
        <v-tab :value="1" class="setup-tab">1. Connection</v-tab>
        <v-tab :value="2" :disabled="!isDbConnected" class="setup-tab">2. Terminal</v-tab>
      </v-tabs>

      <!-- Alert feedbacks -->
      <v-alert
        v-if="connectionError"
        type="error"
        :text="connectionError"
        variant="flat"
        density="compact"
        class="mb-3 text-left text-caption"
        closable
        @click:close="connectionError = ''"
      />
      <v-alert
        v-if="connectionSuccess"
        type="success"
        :text="connectionSuccess"
        variant="flat"
        density="compact"
        class="mb-3 text-left text-caption"
        closable
        @click:close="connectionSuccess = ''"
      />

      <v-window v-model="tab" :touch="false">
        <!-- Tab 1: Database Setup -->
        <v-window-item :value="1">
          <div class="section-title mb-2">Connection Mode</div>
          
          <v-select
            v-model="engineMode"
            :items="[
              { title: 'Auto Configure (Same PC / NComputing)', value: 'auto' },
              { title: 'IMS Hub Sync (Recommended)', value: 'hub' },
              { title: 'SQLite Database', value: 'sqlite' },
              { title: 'MySQL Server', value: 'mysql' }
            ]"
            label="Mode"
            variant="outlined"
            density="compact"
            hide-details="auto"
            class="mb-2"
            @update:model-value="onModeChange"
          />

          <div v-if="engineMode === 'hub'">
            <v-text-field
              v-model="hubUrl"
              label="IMS Hub URL"
              placeholder="http://192.168.1.10:8356"
              variant="outlined"
              density="compact"
              hide-details="auto"
              :error-messages="errors.hubUrl"
              @input="errors.hubUrl = ''; isDbConnected = false; connectionSuccess = ''"
              class="mb-2"
            />
            <v-text-field
              v-model="shopCode"
              label="Institute / Shop Code"
              placeholder="Shop Code from IMS Pro"
              variant="outlined"
              density="compact"
              hide-details="auto"
              :error-messages="errors.shopCode"
              @input="errors.shopCode = ''; isDbConnected = false; connectionSuccess = ''"
              class="mb-2"
            />
          </div>

          <div v-else-if="engineMode === 'sqlite'" class="d-flex align-center mb-2">
            <v-text-field
              v-model="sqlitePath"
              label="SQLite DB File Path"
              placeholder="C:/data/ims.sqlite"
              variant="outlined"
              density="compact"
              hide-details="auto"
              :error-messages="errors.sqlitePath"
              @input="errors.sqlitePath = ''; isDbConnected = false; connectionSuccess = ''"
              class="flex-grow-1 mr-2"
            />
            <v-btn
              color="cyan"
              variant="outlined"
              size="small"
              height="38"
              prepend-icon="mdi-folder-open-outline"
              class="mr-1"
              @click="pickSqliteFile"
            >
              Browse
            </v-btn>
            <v-btn
              color="success"
              variant="outlined"
              size="small"
              height="38"
              prepend-icon="mdi-database-plus-outline"
              @click="createNewSqliteFile"
            >
              New
            </v-btn>
          </div>

          <div v-else>
            <div class="row-flex mb-2">
              <v-text-field
                v-model="mysqlHost"
                label="MySQL Host"
                placeholder="localhost"
                variant="outlined"
                density="compact"
                hide-details="auto"
                :error-messages="errors.mysqlHost"
                @input="errors.mysqlHost = ''; isDbConnected = false; connectionSuccess = ''"
                class="flex-grow-1 mr-2"
              />
              <v-text-field
                v-model="mysqlPort"
                label="Port"
                variant="outlined"
                density="compact"
                hide-details="auto"
                :error-messages="errors.mysqlPort"
                @input="errors.mysqlPort = ''; isDbConnected = false; connectionSuccess = ''"
                style="max-width: 96px"
              />
            </div>
            <div class="row-flex mb-2">
              <v-text-field
                v-model="mysqlUser"
                label="Username"
                variant="outlined"
                density="compact"
                hide-details="auto"
                :error-messages="errors.mysqlUser"
                @input="errors.mysqlUser = ''; isDbConnected = false; connectionSuccess = ''"
                class="flex-grow-1 mr-2"
              />
              <v-text-field
                v-model="mysqlPass"
                label="Password"
                type="password"
                variant="outlined"
                density="compact"
                hide-details="auto"
                @input="isDbConnected = false; connectionSuccess = ''"
                class="flex-grow-1"
              />
            </div>
            <v-text-field
              v-model="mysqlDb"
              label="Database Name"
              variant="outlined"
              density="compact"
              hide-details="auto"
              :error-messages="errors.mysqlDb"
              @input="errors.mysqlDb = ''; isDbConnected = false; connectionSuccess = ''"
              class="mb-2"
            />
          </div>

          <div class="setup-footer mt-3">
            <v-btn
              color="grey-darken-1"
              variant="flat"
              size="small"
              prepend-icon="mdi-refresh"
              @click="handleReset"
              class="action-btn"
            >
              Reset
            </v-btn>
            <v-btn
              color="cyan-darken-1"
              variant="flat"
              size="small"
              append-icon="mdi-swap-horizontal"
              @click="testConnection"
              :loading="isConnecting"
              class="action-btn text-white"
            >
              {{ engineMode === 'hub' ? 'Pair & Sync' : 'Test Connection' }}
            </v-btn>
          </div>
        </v-window-item>

        <!-- Tab 2: Terminal Setup -->
        <v-window-item :value="2">
          <div class="d-flex align-center justify-space-between mb-2">
            <div class="section-title">PC &amp; Machine Identifiers</div>
            <v-chip
              v-if="detectedSession"
              size="x-small"
              variant="tonal"
              :color="detectedSession.isThinSession ? 'info' : 'success'"
            >
              {{
                detectedSession.isThinSession
                  ? `Session: ${detectedSession.sessionName} (${detectedSession.loggedUser})`
                  : `Host Console (${detectedSession.loggedUser})`
              }}
            </v-chip>
          </div>
          
          <div class="row-flex mb-2">
            <v-text-field
              v-model="pcName"
              label="PC Name"
              placeholder="lab-pc-1"
              variant="outlined"
              density="compact"
              hide-details="auto"
              :error-messages="errors.pcName"
              @input="errors.pcName = ''"
              class="flex-grow-1 mr-2"
            />
            <v-text-field
              v-model="ipAddress"
              label="IP Address"
              placeholder="192.168.1.15"
              variant="outlined"
              density="compact"
              hide-details="auto"
              :error-messages="errors.ipAddress"
              @input="errors.ipAddress = ''"
              class="flex-grow-1"
            />
          </div>

          <div class="row-flex mb-2">
            <v-text-field
              v-model="machineNo"
              label="Machine No."
              placeholder="1"
              variant="outlined"
              density="compact"
              hide-details="auto"
              :error-messages="errors.machineNo"
              @input="errors.machineNo = ''"
              class="flex-grow-1 mr-2"
            />
            <v-text-field
              v-model="machineCode"
              label="Machine Code"
              placeholder="LAB001"
              variant="outlined"
              density="compact"
              hide-details="auto"
              :error-messages="errors.machineCode"
              @input="errors.machineCode = ''"
              class="flex-grow-1"
            />
          </div>

          <div class="section-title mb-2 mt-2">Server Connection</div>

          <div class="row-flex mb-3">
            <v-text-field
              v-model="wsHost"
              label="Server IP"
              placeholder="192.168.1.10"
              variant="outlined"
              density="compact"
              hide-details="auto"
              :error-messages="errors.wsHost"
              @input="errors.wsHost = ''"
              class="flex-grow-1 mr-2"
            />
            <v-text-field
              v-model="wsPort"
              label="Port"
              placeholder="9001"
              variant="outlined"
              density="compact"
              hide-details="auto"
              :error-messages="errors.wsPort"
              @input="errors.wsPort = ''"
              style="max-width: 96px"
            />
          </div>

          <div class="setup-footer">
            <v-btn
              color="grey-darken-1"
              variant="flat"
              size="small"
              prepend-icon="mdi-arrow-left"
              @click="tab = 1"
              class="action-btn"
            >
              Back
            </v-btn>
            <v-btn
              color="cyan-darken-1"
              variant="flat"
              size="small"
              append-icon="mdi-check"
              @click="handleSave"
              :loading="isSaving"
              :disabled="isSaving"
              class="action-btn text-white"
            >
              Save &amp; Complete
            </v-btn>
          </div>
        </v-window-item>
      </v-window>
    </v-card>

    <ExitPasswordDialog v-model="showExitDialog" mode="exit" />
  </div>
</template>

<style scoped>
.setup-container {
  width: 100vw;
  height: 100vh;
  display: flex;
  align-items: center;
  justify-content: center;
  background-color: #0b1120;
  font-family: 'Segoe UI', Inter, sans-serif;
  overflow-y: auto;
  padding: 12px;
}

.setup-container.light-theme {
  background-color: #eef2f6;
}

.setup-card {
  width: 100%;
  max-width: 450px;
  background-color: #131c31 !important;
  border-color: rgba(6, 229, 240, 0.25) !important;
  border-radius: 8px !important;
  color: #ffffff;
}

.setup-container.light-theme .setup-card {
  background-color: #ffffff !important;
  border-color: rgba(0, 0, 0, 0.12) !important;
  color: #1a1a1a;
}

.setup-title {
  font-size: 1.15rem;
  font-weight: 700;
  color: #06e5f0;
}

.setup-container.light-theme .setup-title {
  color: #004b87;
}

.setup-subtitle {
  font-size: 0.78rem;
  opacity: 0.72;
}

.theme-tabs {
  background: transparent !important;
  border-bottom: 1px solid rgba(255, 255, 255, 0.1);
}

.setup-container.light-theme .theme-tabs {
  border-bottom: 1px solid rgba(0, 0, 0, 0.1);
}

.setup-tab {
  text-transform: none;
  font-weight: 600;
  font-size: 0.8rem;
  color: rgba(255, 255, 255, 0.6) !important;
}

.setup-container.light-theme .setup-tab {
  color: rgba(0, 0, 0, 0.6) !important;
}

.section-title {
  font-size: 0.75rem;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.8px;
  color: #9b5cff;
}

.setup-container.light-theme .section-title {
  color: #505050;
}

.row-flex {
  display: flex;
  width: 100%;
}

.flex-grow-1 {
  flex-grow: 1;
}

.setup-footer {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.action-btn {
  text-transform: none;
  font-weight: 600;
  border-radius: 6px;
}
</style>
