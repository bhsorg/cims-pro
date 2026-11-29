import { ref } from "vue";
import { defineStore } from "pinia";

export const useSetupStore = defineStore(
  "setup",
  () => {
    const isConfigured = ref(false);
    const isClassConnectEnabled = ref(false);
    const dbType = ref<"sqlite" | "mysql">("mysql");
    const hubMode = ref(false);
    const hubUrl = ref("");
    const shopCode = ref("");
    const uiMode = ref<"cims" | "windows">("cims");

    // Database credentials
    const sqlitePath = ref("");
    const mysqlHost = ref("localhost");
    const mysqlPort = ref("3307");
    const mysqlUser = ref("root");
    const mysqlPass = ref("");
    const mysqlDb = ref("ims_pro_db");

    // PC configuration
    const pcName = ref("");
    const ipAddress = ref("");
    const machineNo = ref("");
    const machineCode = ref("");

    // WebSocket server (admin/teacher server)
    const wsHost = ref("");
    const wsPort = ref("9001");

    function saveSetup(config: {
      dbType: "sqlite" | "mysql";
      hubMode?: boolean;
      hubUrl?: string;
      shopCode?: string;
      sqlitePath: string;
      mysqlHost: string;
      mysqlPort: string;
      mysqlUser: string;
      mysqlPass: string;
      mysqlDb: string;
      pcName: string;
      ipAddress: string;
      machineNo: string;
      machineCode: string;
      wsHost: string;
      wsPort: string;
    }) {
      dbType.value = config.dbType;
      hubMode.value = config.hubMode ?? false;
      hubUrl.value = config.hubUrl ?? "";
      shopCode.value = config.shopCode ?? "";
      sqlitePath.value = config.sqlitePath;
      mysqlHost.value = config.mysqlHost;
      mysqlPort.value = config.mysqlPort;
      mysqlUser.value = config.mysqlUser;
      mysqlPass.value = config.mysqlPass;
      mysqlDb.value = config.mysqlDb;
      pcName.value = config.pcName;
      ipAddress.value = config.ipAddress;
      machineNo.value = config.machineNo;
      machineCode.value = config.machineCode;
      wsHost.value = config.wsHost;
      wsPort.value = config.wsPort;
      isConfigured.value = true;
    }

    function resetSetup() {
      isConfigured.value = false;
      hubMode.value = false;
      hubUrl.value = "";
      shopCode.value = "";
      sqlitePath.value = "";
      mysqlHost.value = "";
      mysqlPort.value = "3306";
      mysqlUser.value = "";
      mysqlPass.value = "";
      mysqlDb.value = "";
      pcName.value = "";
      ipAddress.value = "";
      machineNo.value = "";
      machineCode.value = "";
      wsHost.value = "";
      wsPort.value = "9001";
    }

    return {
      isConfigured,
      isClassConnectEnabled,
      dbType,
      hubMode,
      hubUrl,
      shopCode,
      uiMode,
      sqlitePath,
      mysqlHost,
      mysqlPort,
      mysqlUser,
      mysqlPass,
      mysqlDb,
      pcName,
      ipAddress,
      machineNo,
      machineCode,
      wsHost,
      wsPort,
      saveSetup,
      resetSetup,
    };
  },
  {
    persist: true,
  }
);
