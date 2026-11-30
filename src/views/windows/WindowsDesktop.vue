<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted, watch } from "vue";
import { useAuthStore } from "../../stores/auth";
import { useSetupStore } from "../../stores/setup";
import { useClock } from "../../composables/useClock";
import { useSystemSettings } from "../../composables/useSystemSettings";
import DesktopVectorWallpaper, { type VectorPattern } from "../../components/DesktopVectorWallpaper.vue";
import DesktopHighlightCard from "../../components/DesktopHighlightCard.vue";
import TaskbarSyncIndicator from "../../components/TaskbarSyncIndicator.vue";
import TechVocabularyDialog from "../../components/TechVocabularyDialog.vue";
import TeacherAttendanceDialog from "../teacher/TeacherAttendanceDialog.vue";
import TeacherAccountsDialog from "../teacher/TeacherAccountsDialog.vue";
import TeacherQuestionsDialog from "../teacher/TeacherQuestionsDialog.vue";
import { invoke } from "@tauri-apps/api/core";
import { useMonitoring } from "../../composables/useMonitoring";
import { useLabTimer } from "../../composables/useLabTimer";
import TeacherScreen from "../cims/TeacherScreen.vue";

import StudentExaminations from "../cims/StudentExaminations.vue";

const authStore = useAuthStore();
const showTeacherAttendance = ref(false);
const showTeacherAccounts = ref(false);
const showTeacherQuestions = ref(false);
const setupStore = useSetupStore();

import maleAvatar from "../../assets/male.png";
import femaleAvatar from "../../assets/female.png";
import teacherMaleAvatar from "../../assets/teacher_male.png";
import teacherFemaleAvatar from "../../assets/teacher_female.png";

const dbPath = computed(() => {
  if (setupStore.dbType === "sqlite") {
    return setupStore.sqlitePath;
  } else {
    return `mysql://${setupStore.mysqlUser}:${setupStore.mysqlPass}@${setupStore.mysqlHost}:${setupStore.mysqlPort}/${setupStore.mysqlDb}`;
  }
});

// System States
const startMenuOpen = ref(false);
const actionCenterOpen = ref(false);

// Use Clock composable with 12-hour setting
const { currentTime, currentDate } = useClock(true);
const { remainingSeconds, formattedRemaining, labWarning } = useLabTimer();

// Use monitoring composable for screen sharing & chat
const {
  wsStatus,
  isTeacherSharing,
  teacherFrame,
  chatMessages,
  receivedFiles,
  sendChat,
  stopMonitoring,
  startMonitoring,
} = useMonitoring();

async function handleSendFile() {
  const input = document.createElement('input');
  input.type = 'file';
  input.onchange = async () => {
    const file = input.files?.[0];
    if (file) {
      console.log('File selected:', file.name);
    }
  };
  input.click();
}

// Use SystemSettings composable
const { brightness, isDark, desktopIconSize: iconSize, desktopSortBy: sortBy, setDarkTheme } = useSystemSettings();

// Mock Desktop Shortcuts
interface Shortcut {
  id: number;
  label: string;
  icon: string;
  color: string;
  path?: string;
  iconUrl?: string;
}

function buildBaseShortcuts(): Shortcut[] {
  const isTeacher = authStore.user?.role_id === 2;
  const base: Shortcut[] = [
    { id: 1, label: "This PC", icon: "mdi-monitor", color: "#ffffff", path: "shell:MyComputerFolder" },
    { id: 2, label: "Recycle Bin", icon: "mdi-delete-outline", color: "#ffffff", path: "shell:RecycleBinFolder" },
    { id: 3, label: "Microsoft Edge", icon: "mdi-compass-outline", color: "#0078d7", path: "https://www.microsoft.com/edge" },
    { id: 4, label: "File Explorer", icon: "mdi-folder-outline", color: "#ffb900", path: "shell:Personal" },
    { id: 5, label: "Control Panel", icon: "mdi-cog-outline", color: "#ffffff", path: "shell:ControlPanelFolder" },
    { id: 6, label: "Word", icon: "mdi-file-word-outline", color: "#2b579a", path: "winword.exe" },
    { id: 7, label: "Excel", icon: "mdi-file-excel-outline", color: "#107c41", path: "excel.exe" },
  ];
  if (isTeacher) {
    return [
      ...base,
      { id: 201, label: "Attendance", icon: "mdi-calendar-check-outline", color: "#38bdf8" },
      { id: 202, label: "Accounts", icon: "mdi-currency-inr", color: "#4ade80" },
      { id: 203, label: "Questions", icon: "mdi-help-circle-outline", color: "#fbbf24" },
      { id: 103, label: "Login History", icon: "mdi-history", color: "#ffffff" },
    ];
  }
  return [
    ...base,
    { id: 101, label: "My Profile", icon: "mdi-account-box-outline", color: "#ffffff" },
    { id: 102, label: "My Fees", icon: "mdi-cash-register", color: "#ffffff" },
    { id: 103, label: "Login History", icon: "mdi-history", color: "#ffffff" },
    { id: 104, label: "Tech Vocabulary", icon: "mdi-book-alphabet", color: "#ffffff" },
  ];
}

const desktopShortcuts = ref<Shortcut[]>(buildBaseShortcuts());

// Context menu state
const contextMenu = ref({
  show: false,
  x: 0,
  y: 0
});
const activeSubmenu = ref<string | null>(null);

const computedIconSize = computed(() => {
  if (iconSize.value === 'small') return 24;
  if (iconSize.value === 'large') return 48;
  return 32; // Default for Windows view
});

const iconSizeClass = computed(() => `size-${iconSize.value}`);

function setIconSize(size: 'small' | 'medium' | 'large') {
  iconSize.value = size;
  contextMenu.value.show = false;
}

function setSortBy(sortType: 'default' | 'name') {
  sortBy.value = sortType;
  contextMenu.value.show = false;
}

// Watch sortBy to apply sorting dynamically
watch(sortBy, () => {
  if (desktopShortcuts.value) {
    applySorting();
  }
});

function applySorting() {
  if (sortBy.value === 'name') {
    desktopShortcuts.value.sort((a, b) => a.label.toLowerCase().localeCompare(b.label.toLowerCase()));
  } else {
    // default: defaults first (id < 10), then shortcuts sorted by name
    const defaults = desktopShortcuts.value.filter(i => i.id < 10);
    const shortcuts = desktopShortcuts.value.filter(i => i.id >= 10);
    defaults.sort((a, b) => a.id - b.id);
    shortcuts.sort((a, b) => a.label.toLowerCase().localeCompare(b.label.toLowerCase()));
    desktopShortcuts.value = [...defaults, ...shortcuts];
  }
}

function showContextMenu(e: MouseEvent) {
  const target = e.target as HTMLElement | null;
  if (
    target?.closest(
      ".shortcut-item, .desktop-icon, .taskbar-win, .taskbar, .start-menu, .action-center, .context-menu, .win-search-results, .v-overlay"
    )
  ) {
    closeAllPanels();
    return;
  }
  closeAllPanels();
  contextMenu.value.show = true;
  contextMenu.value.x = e.clientX;
  contextMenu.value.y = e.clientY;
  activeSubmenu.value = null;
}

async function handleRefresh() {
  closeAllPanels();
  contextMenu.value.show = false;

  try {
    desktopShortcuts.value = buildBaseShortcuts();
    const shortcuts: any = await invoke('get_desktop_shortcuts');
    let idCounter = 10;
    for (const shortcut of shortcuts) {
      desktopShortcuts.value.push({
        id: idCounter++,
        label: shortcut.name,
        icon: getAppIcon(shortcut.name),
        iconUrl: shortcut.icon,
        color: "#ffffff",
        path: shortcut.path
      });
    }
    applySorting();
  } catch (err) {
    console.error('Failed to refresh desktop shortcuts:', err);
  }
}

// Mock Start Menu Apps


// Mock Start Menu Pinned Tiles
interface TileItem {
  id: number;
  title: string;
  icon: string;
  size: "small" | "medium" | "large";
  color: string;
  path?: string;
}

const pinnedTiles = ref<TileItem[]>([
  { id: 1, title: "My Profile", icon: "mdi-account-box-outline", size: "medium", color: "#0078d7" },
  { id: 2, title: "My Fee", icon: "mdi-cash-register", size: "medium", color: "#107c41" },
  { id: 3, title: "Notifications", icon: "mdi-bell-outline", size: "medium", color: "#0078d7" },
  { id: 4, title: "Examinations", icon: "mdi-file-document-multiple-outline", size: "medium", color: "#d13438" },
  { id: 5, title: "Results", icon: "mdi-trophy-outline", size: "medium", color: "#ca5010" },
  { id: 6, title: "Settings", icon: "mdi-cog-outline", size: "medium", color: "#505050" },
  { id: 7, title: "Calculator", icon: "mdi-calculator-variant-outline", size: "medium", color: "#0078d7", path: "calc.exe" },
  { id: 8, title: "Calendar", icon: "mdi-calendar-outline", size: "medium", color: "#e06000", path: "outlookcal:" },
  { id: 9, title: "Docs", icon: "mdi-file-word-outline", size: "medium", color: "#2b579a", path: "winword.exe" },
  { id: 10, title: "Sheets", icon: "mdi-file-excel-outline", size: "medium", color: "#107c41", path: "excel.exe" },
  { id: 11, title: "Presentation", icon: "mdi-file-powerpoint-outline", size: "medium", color: "#b7472a", path: "powerpnt.exe" },
  { id: 12, title: "Live Lab", icon: "mdi-monitor-screenshot", size: "medium", color: "#8764b8" },
  { id: 13, title: "Login History", icon: "mdi-history", size: "medium", color: "#6b6b6b" },
  { id: 14, title: "Tech Vocabulary", icon: "mdi-book-alphabet", size: "medium", color: "#0284c7" }
]);

const showVocabularyDialog = ref(false);

// Mock Action Center Settings
interface QuickAction {
  id: number;
  label: string;
  icon: string;
  active: boolean;
}

const quickActions = ref<QuickAction[]>([
  { id: 1, label: "Wi-Fi", icon: "mdi-wifi", active: true },
  { id: 2, label: "Bluetooth", icon: "mdi-bluetooth", active: false },
  { id: 3, label: "Location", icon: "mdi-map-marker-outline", active: false },
  { id: 4, label: "Airplane mode", icon: "mdi-airplane", active: false },
  { id: 5, label: "Dark mode", icon: "mdi-weather-night", active: isDark.value },
  { id: 7, label: "VPN", icon: "mdi-shield-lock-outline", active: false },
  { id: 8, label: "Class Connect+", icon: "mdi-lan-connect", active: false },
  { id: 9, label: "Project", icon: "mdi-monitor-multiple", active: false }
]);

watch(() => quickActions.value[4].active, (isNight) => {
  setDarkTheme(isNight);
});

watch(isDark, (newVal) => {
  quickActions.value[4].active = newVal;
});

watch(wsStatus, (status) => {
  const isConnected = status !== "disconnected";
  const qa = quickActions.value.find((q) => q.label === "Class Connect+");
  if (qa) {
    qa.active = isConnected;
  }
}, { immediate: true });

// Mock Notifications
interface WinNotification {
  id: number;
  app: string;
  time: string;
  title: string;
  message: string;
}

const notifications = ref<WinNotification[]>([]);

function formatTime(createdAt: string | null): string {
  if (!createdAt) return "Just now";
  const parts = createdAt.split(" ");
  if (parts.length > 1) {
    const timeParts = parts[1].split(":");
    if (timeParts.length >= 2) {
      // Convert 24h to 12h format
      let hour = parseInt(timeParts[0]);
      const min = timeParts[1];
      const ampm = hour >= 12 ? "PM" : "AM";
      hour = hour % 12;
      hour = hour ? hour : 12; // the hour '0' should be '12'
      return `${hour}:${min} ${ampm}`;
    }
  }
  return createdAt;
}

async function fetchNotifications() {
  if (!setupStore.isConfigured) return;
  try {
    const list: any = await invoke("get_client_notifications", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
    });
    notifications.value = list.map((n: any) => ({
      id: n.id,
      app: "Instructor Alert",
      time: formatTime(n.created_at),
      title: n.title,
      message: n.body,
    }));
  } catch (err) {
    console.error("Failed to fetch notifications from database:", err);
  }
}

async function dismissNotification(id: number) {
  try {
    await invoke("mark_client_notification_read", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      notificationId: id,
    });
    await fetchNotifications();
  } catch (err) {
    console.error("Failed to dismiss notification:", err);
  }
}

// UI Toggles
function toggleStartMenu() {
  startMenuOpen.value = !startMenuOpen.value;
  if (startMenuOpen.value) {
    actionCenterOpen.value = false;
  }
}

function toggleActionCenter() {
  actionCenterOpen.value = !actionCenterOpen.value;
  if (actionCenterOpen.value) {
    startMenuOpen.value = false;
  }
}

function closeAllPanels() {
  startMenuOpen.value = false;
  actionCenterOpen.value = false;
  contextMenu.value.show = false;
  searchQuery.value = "";
}

const searchQuery = ref("");
const searchResults = computed(() => {
  const q = searchQuery.value.toLowerCase().trim();
  if (!q) return [];
  const items: Array<{ key: string; label: string; icon: string; kind: string; raw: any; type: "shortcut" | "app" }> = [];
  for (const sc of desktopShortcuts.value) {
    if (sc.label && sc.label.toLowerCase().includes(q)) {
      items.push({ key: `sc-${sc.id}`, label: sc.label, icon: sc.icon, kind: "Shortcut", raw: sc, type: "shortcut" });
    }
  }
  for (const app of installedApps.value) {
    if (app.name && app.name.toLowerCase().includes(q)) {
      items.push({ key: `app-${app.name}`, label: app.name, icon: "mdi-application", kind: "App", raw: app, type: "app" });
    }
  }
  return items.slice(0, 8);
});

async function handleSearchSelect(item: { raw: any; type: "shortcut" | "app" }) {
  searchQuery.value = "";
  if (item.type === "shortcut") {
    await handleShortcutClick(item.raw);
  } else {
    await handleAppClick(item.raw);
  }
}

async function handleSearchEnter() {
  if (searchResults.value.length > 0) {
    await handleSearchSelect(searchResults.value[0]);
  }
}

interface ColorTheme {
  id: string;
  name: string;
  primaryColor: string;
  secondaryColor: string;
  vectorPattern?: VectorPattern;
}

const colorThemes = ref<ColorTheme[]>([
  { id: "bloom", name: "Windows Bloom", primaryColor: "#0a2540", secondaryColor: "#1d74d4", vectorPattern: "bloom" },
  { id: "peaks", name: "Alpine Peaks", primaryColor: "#0c1e2e", secondaryColor: "#0284c7", vectorPattern: "peaks" },
  { id: "prism", name: "Geometric Prism", primaryColor: "#171438", secondaryColor: "#4f46e5", vectorPattern: "prism" },
  { id: "circuit", name: "Tech Circuit", primaryColor: "#091e1a", secondaryColor: "#059669", vectorPattern: "circuit" },
  { id: "horizon", name: "Warm Horizon", primaryColor: "#29120c", secondaryColor: "#ea580c", vectorPattern: "horizon" },
  { id: "blue", name: "Windows Blue", primaryColor: "#004b87", secondaryColor: "#0078d7" },
  { id: "slate", name: "Slate Gray", primaryColor: "#2a2e33", secondaryColor: "#5a626a" },
  { id: "green", name: "Forest Green", primaryColor: "#1e3f20", secondaryColor: "#2e7d32" },
  { id: "orange", name: "Sunset Orange", primaryColor: "#8c330c", secondaryColor: "#e65100" },
  { id: "purple", name: "Purple Mist", primaryColor: "#4a154b", secondaryColor: "#7b1fa2" }
]);

const activeThemeId = ref("bloom");

const activeVectorPattern = computed<VectorPattern | null>(() => {
  return colorThemes.value.find((t) => t.id === activeThemeId.value)?.vectorPattern ?? null;
});

const showPersonalizeDialog = ref(false);
const customThemeBackup = ref<CustomTheme | null>(null);
const activeThemeIdBackup = ref("");
const isDarkBackup = ref(false);

interface CustomTheme {
  bgColor: string;
  taskbarBg: string;
  panelBg: string;
  sidebarBg: string;
  accentColor: string;
}

const DEFAULT_CUSTOM_THEME: CustomTheme = {
  bgColor: "#004b87",
  taskbarBg: "#0c2a45",
  panelBg: "#10385c",
  sidebarBg: "#0c2a45",
  accentColor: "#0078d7"
};

const customTheme = ref<CustomTheme>({ ...DEFAULT_CUSTOM_THEME });

const customThemeFields: Array<{ key: keyof CustomTheme; label: string }> = [
  { key: "bgColor", label: "Desktop Wallpaper" },
  { key: "taskbarBg", label: "Taskbar Background" },
  { key: "panelBg", label: "Start Menu & Panels" },
  { key: "sidebarBg", label: "Start Menu Sidebar" },
  { key: "accentColor", label: "Accent / Highlight" }
];

const HEX_COLOR_RE = /^#[0-9A-Fa-f]{6}$/;

function isHexColor(val: string): boolean {
  return HEX_COLOR_RE.test((val || "").trim());
}

const hexColorRule = (val: string) => isHexColor(val) || "Use #RRGGBB";

const isCustomThemeValid = computed(() => {
  if (activeThemeId.value !== "custom") return true;
  return customThemeFields.every((f) => isHexColor(customTheme.value[f.key]));
});

const previewThemePalette = computed<CustomTheme>(() => {
  if (activeThemeId.value === "custom") {
    return customTheme.value;
  }
  const preset = colorThemes.value.find((t) => t.id === activeThemeId.value) || colorThemes.value[0];
  if (!isDark.value) {
    return {
      bgColor: "#e2ebf0",
      taskbarBg: "#dce1eb",
      panelBg: "#f0f4f8",
      sidebarBg: "#e3e8f0",
      accentColor: preset.secondaryColor
    };
  }
  return {
    bgColor: preset.primaryColor,
    taskbarBg: preset.primaryColor,
    panelBg: preset.primaryColor,
    sidebarBg: preset.secondaryColor,
    accentColor: preset.secondaryColor
  };
});

const customThemeStyles = computed(() => {
  if (activeThemeId.value !== "custom") return {};
  return {
    "--custom-bg-color": customTheme.value.bgColor,
    "--custom-taskbar-bg": customTheme.value.taskbarBg,
    "--custom-panel-bg": customTheme.value.panelBg,
    "--custom-sidebar-bg": customTheme.value.sidebarBg,
    "--custom-accent-color": customTheme.value.accentColor,
  };
});

function openPersonalizeModal() {
  closeAllPanels();
  customThemeBackup.value = { ...customTheme.value };
  activeThemeIdBackup.value = activeThemeId.value;
  isDarkBackup.value = isDark.value;
  showPersonalizeDialog.value = true;
}

function cancelPersonalizeModal() {
  if (customThemeBackup.value) {
    customTheme.value = { ...customThemeBackup.value };
  }
  activeThemeId.value = activeThemeIdBackup.value;
  setDarkTheme(isDarkBackup.value);
  showPersonalizeDialog.value = false;
}

function selectThemeInModal(themeId: string) {
  activeThemeId.value = themeId;
}

function resetCustomThemeDefaults() {
  customTheme.value = { ...DEFAULT_CUSTOM_THEME };
}

function saveCustomThemeSettings() {
  if (!isCustomThemeValid.value) return;
  const loginId = authStore.user?.login_id || "guest";
  localStorage.setItem(`cims-custom-theme-${loginId}`, JSON.stringify(customTheme.value));
  localStorage.setItem(`cims-desktop-theme-id-${loginId}`, activeThemeId.value);
  showPersonalizeDialog.value = false;
}

function changeColorTheme(themeId: string) {
  const loginId = authStore.user?.login_id || "guest";
  activeThemeId.value = themeId;
  localStorage.setItem(`cims-desktop-theme-id-${loginId}`, themeId);
  contextMenu.value.show = false;
}

const installedApps = ref<any[]>([]);

function getAppIcon(name: string): string {
  const n = name.toLowerCase();
  if (n.includes("chrome")) return "mdi-google-chrome";
  if (n.includes("edge")) return "mdi-compass-outline";
  if (n.includes("firefox")) return "mdi-firefox";
  if (n.includes("word")) return "mdi-file-word-outline";
  if (n.includes("excel")) return "mdi-file-excel-outline";
  if (n.includes("powerpoint")) return "mdi-file-powerpoint-outline";
  if (n.includes("paint")) return "mdi-palette-outline";
  if (n.includes("notepad")) return "mdi-file-document-edit-outline";
  if (n.includes("calculator")) return "mdi-calculator-variant-outline";
  if (n.includes("calendar")) return "mdi-calendar-outline";
  if (n.includes("camera")) return "mdi-camera-outline";
  if (n.includes("settings") || n.includes("control panel")) return "mdi-cog-outline";
  if (n.includes("store")) return "mdi-storefront-outline";
  if (n.includes("mail") || n.includes("outlook")) return "mdi-email-outline";
  if (n.includes("folder") || n.includes("file explorer")) return "mdi-folder-outline";
  if (n.includes("terminal") || n.includes("cmd") || n.includes("powershell")) return "mdi-console";
  if (n.includes("code") || n.includes("vs code") || n.includes("visual studio")) return "mdi-xml";
  if (n.includes("discord")) return "mdi-discord";
  if (n.includes("steam")) return "mdi-steam";
  if (n.includes("spotify")) return "mdi-spotify";
  return "mdi-application-outline";
}

const showAlertInfoDialog = ref(false);
const alertInfoTitle = ref("");
const alertInfoMessage = ref("");

const showExaminationsCenter = ref(false);
const examCenterDefaultTab = ref("exams");


const showProfileDialog = ref(false);
const loadingProfile = ref(false);
const profileError = ref("");
const studentProfile = ref<any>(null);

const displayProfileAvatar = computed(() => {
  if (studentProfile.value?.avatar) {
    return studentProfile.value.avatar;
  }
  const isTeacher = authStore.user?.role_id === 2;
  const gender = (studentProfile.value?.gender || authStore.user?.gender || "Male").toLowerCase();
  if (isTeacher) {
    return gender === "female" ? teacherFemaleAvatar : teacherMaleAvatar;
  } else {
    return gender === "female" ? femaleAvatar : maleAvatar;
  }
});

const showFeesDialog = ref(false);
const loadingFees = ref(false);
const feesError = ref("");
const studentFeeDetails = ref<any>(null);

// Login History state
const showHistoryDialog = ref(false);
const loadingHistory = ref(false);
const historyError = ref("");
const loginHistoryList = ref<any[]>([]);
const historySearch = ref("");
const historyPage = ref(1);
const historyItemsPerPage = ref(10);

const filteredHistory = computed(() => {
  if (!loginHistoryList.value) return [];
  const q = historySearch.value.toLowerCase().trim();
  if (!q) return loginHistoryList.value;
  return loginHistoryList.value.filter(item => {
    return (
      (item.pc_name || "").toLowerCase().includes(q) ||
      (item.pc_user_name || "").toLowerCase().includes(q) ||
      (item.ip_address || "").toLowerCase().includes(q) ||
      (item.login_at || "").toLowerCase().includes(q) ||
      (item.logout_at || "").toLowerCase().includes(q)
    );
  });
});

const totalHistoryPages = computed(() => {
  return Math.ceil(filteredHistory.value.length / historyItemsPerPage.value) || 1;
});

const paginatedHistory = computed(() => {
  const start = (historyPage.value - 1) * historyItemsPerPage.value;
  const end = start + historyItemsPerPage.value;
  return filteredHistory.value.slice(start, end);
});

function formatDateTime(dateStr: string | null | undefined): string {
  if (!dateStr) return "N/A";
  try {
    const d = new Date(dateStr);
    if (isNaN(d.getTime())) return dateStr;
    const day = String(d.getDate()).padStart(2, '0');
    const month = String(d.getMonth() + 1).padStart(2, '0');
    const year = d.getFullYear();
    let hours = d.getHours();
    const minutes = String(d.getMinutes()).padStart(2, '0');
    const ampm = hours >= 12 ? 'PM' : 'AM';
    hours = hours % 12;
    hours = hours ? hours : 12;
    return `${day}-${month}-${year} ${hours}:${minutes} ${ampm}`;
  } catch (e) {
    return dateStr;
  }
}

async function openHistoryDialog() {

  if (!authStore.user?.id) {
    historyError.value = "No user logged in.";
    showHistoryDialog.value = true;
    return;
  }
  showHistoryDialog.value = true;
  loadingHistory.value = true;
  historyError.value = "";
  historyPage.value = 1;
  historySearch.value = "";
  try {
    const list = await invoke("get_login_history", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      userId: authStore.user.id
    }) as any[];
    loginHistoryList.value = list;
  } catch (err) {
    console.error("Failed to load login history:", err);
    historyError.value = String(err);
  } finally {
    loadingHistory.value = false;
  }
}

const showChangePasswordDialog = ref(false);
const changingPassword = ref(false);
const changePasswordError = ref("");
const changePasswordSuccess = ref("");
const currentPassword = ref("");
const newPassword = ref("");
const confirmPassword = ref("");
const showCurrentPassword = ref(false);
const showNewPassword = ref(false);

function openChangePasswordDialog() {
  currentPassword.value = "";
  newPassword.value = "";
  confirmPassword.value = "";
  changePasswordError.value = "";
  changePasswordSuccess.value = "";
  showChangePasswordDialog.value = true;
}

async function handleChangePassword() {
  changePasswordError.value = "";
  changePasswordSuccess.value = "";

  if (!currentPassword.value) {
    changePasswordError.value = "Please enter your current password";
    return;
  }
  if (!newPassword.value) {
    changePasswordError.value = "Please enter a new password";
    return;
  }
  if (newPassword.value.length < 2) {
    changePasswordError.value = "New password must be at least 2 characters";
    return;
  }
  if (newPassword.value !== confirmPassword.value) {
    changePasswordError.value = "New passwords do not match";
    return;
  }
  if (currentPassword.value === newPassword.value) {
    changePasswordError.value = "New password must be different from current password";
    return;
  }

  changingPassword.value = true;
  try {
    const msg = await invoke("change_student_password", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      loginId: authStore.user?.login_id || "",
      currentPassword: currentPassword.value,
      newPassword: newPassword.value,
    });
    changePasswordSuccess.value = String(msg);
    currentPassword.value = "";
    newPassword.value = "";
    confirmPassword.value = "";
  } catch (err) {
    console.error("Change password failed:", err);
    changePasswordError.value = String(err);
  } finally {
    changingPassword.value = false;
  }
}

async function openProfileDialog() {
  if (!authStore.user?.id) {
    profileError.value = "No student logged in.";
    showProfileDialog.value = true;
    return;
  }
  showProfileDialog.value = true;
  loadingProfile.value = true;
  profileError.value = "";
  try {
    const detail = await invoke("get_student_profile", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      studentId: authStore.user.id
    });
    studentProfile.value = detail;
  } catch (err) {
    console.error("Failed to load student profile:", err);
    profileError.value = String(err);
  } finally {
    loadingProfile.value = false;
  }
}

async function openFeesDialog() {
  if (!authStore.user?.id) {
    feesError.value = "No student logged in.";
    showFeesDialog.value = true;
    return;
  }
  showFeesDialog.value = true;
  loadingFees.value = true;
  feesError.value = "";
  try {
    const details = await invoke("get_student_fee_details", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      studentId: authStore.user.id
    });
    studentFeeDetails.value = details;
  } catch (err) {
    console.error("Failed to load student fees:", err);
    feesError.value = String(err);
  } finally {
    loadingFees.value = false;
  }
}

async function handleShortcutClick(shortcut: Shortcut) {
  console.log("Desktop icon double-clicked:", shortcut.label);
  if (shortcut.id === 101) {
    await openProfileDialog();
  } else if (shortcut.id === 102) {
    await openFeesDialog();
  } else if (shortcut.id === 103) {
    await openHistoryDialog();
  } else if (shortcut.id === 104) {
    showVocabularyDialog.value = true;
  } else if (shortcut.id === 201) {
    showTeacherAttendance.value = true;
  } else if (shortcut.id === 202) {
    showTeacherAccounts.value = true;
  } else if (shortcut.id === 203) {
    showTeacherQuestions.value = true;
  } else if (shortcut.label === "Examinations") {
    examCenterDefaultTab.value = "exams";
    showExaminationsCenter.value = true;
  } else if (shortcut.label === "Results") {
    examCenterDefaultTab.value = "results";
    showExaminationsCenter.value = true;
  } else if (shortcut.label === "Word" || shortcut.label === "Excel") {
    const titleMap: Record<string, string> = { "Word": "Docs", "Excel": "Sheets" };
    await launchOfficeApp({ title: titleMap[shortcut.label] || shortcut.label, path: shortcut.path });
  } else if (shortcut.path) {
    try {
      await invoke("launch_app", { path: shortcut.path });
    } catch (err) {
      console.error("Failed to launch app via shortcut:", err);
    }
  }
}

async function handleAppClick(app: any) {
  const name = "title" in app ? app.title : app.name;
  console.log("Opening app:", name);
  closeAllPanels();

  if (name === "My Profile") {
    await openProfileDialog();
  } else if (name === "My Fee") {
    await openFeesDialog();
  } else if (name === "Attendance") {
    showTeacherAttendance.value = true;
  } else if (name === "Accounts") {
    showTeacherAccounts.value = true;
  } else if (name === "Questions") {
    showTeacherQuestions.value = true;
  } else if (name === "Login History") {
    await openHistoryDialog();
  } else if (name === "Tech Vocabulary") {
    showVocabularyDialog.value = true;
  } else if (name === "Notifications") {
    actionCenterOpen.value = true;
  } else if (name === "Settings") {
    actionCenterOpen.value = true;
  } else if (name === "Examinations") {
    examCenterDefaultTab.value = "exams";
    showExaminationsCenter.value = true;
  } else if (name === "Results") {
    examCenterDefaultTab.value = "results";
    showExaminationsCenter.value = true;
  } else if (name === "Live Lab") {
    alertInfoTitle.value = "Live Lab";
    alertInfoMessage.value = "Live Lab portal is active. Waiting for instructor stream invitation.";
    showAlertInfoDialog.value = true;
  } else if (name === "Docs" || name === "Sheets" || name === "Presentation") {
    await launchOfficeApp(app);
  } else if (app.path) {
    try {
      await invoke("launch_app", { path: app.path });
    } catch (err) {
      console.error("Failed to launch app:", err);
    }
  }
}

const officeAppNames: Record<string, string> = {
  "Docs": "Microsoft Word",
  "Sheets": "Microsoft Excel",
  "Presentation": "Microsoft PowerPoint"
};

async function launchOfficeApp(app: any) {
  if (!app.path) return;
  try {
    const installed: boolean = await invoke("check_app_installed", { exeName: app.path });
    if (installed) {
      await invoke("launch_app", { path: app.path });
    } else {
      const friendlyName = officeAppNames[app.title] || app.title;
      alertInfoTitle.value = friendlyName + " Not Found";
      alertInfoMessage.value = `${friendlyName} is not installed on this computer. Please contact your administrator to install it.`;
      showAlertInfoDialog.value = true;
    }
  } catch (err) {
    console.error("Failed to launch office app:", err);
    const friendlyName = officeAppNames[app.title] || app.title;
    alertInfoTitle.value = friendlyName + " Not Found";
    alertInfoMessage.value = `${friendlyName} is not installed on this computer. Please contact your administrator to install it.`;
    showAlertInfoDialog.value = true;
  }
}

async function toggleAction(actionId: number) {
  const action = quickActions.value.find((a) => a.id === actionId);
  if (action) {
    if (action.label === "Class Connect+") {
      if (action.active) {
        setupStore.isClassConnectEnabled = false;
        await stopMonitoring();
      } else {
        setupStore.isClassConnectEnabled = true;
        await startMonitoring();
      }
    } else {
      action.active = !action.active;
    }
  }
}

async function clearNotifications() {
  try {
    await invoke("mark_all_client_notifications_read", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
    });
    await fetchNotifications();
  } catch (err) {
    console.error("Failed to clear notifications:", err);
  }
}

async function logout() {
  if (authStore.user?.login_history_id) {
    try {
      await invoke("logout", {
        dbType: setupStore.dbType,
        dbPath: dbPath.value,
        loginHistoryId: authStore.user.login_history_id,
      });
    } catch (err) {
      console.error("Failed to update logout history:", err);
    }
  }
  authStore.logout();
}

// Keyboard Listeners
function handleGlobalKeydown(e: KeyboardEvent) {
  if (e.key === "Escape") {
    closeAllPanels();
  }
}

let notifIntervalId: any = null;

onMounted(async () => {
  window.addEventListener("keydown", handleGlobalKeydown);
  
  const loginId = authStore.user?.login_id || "guest";
  const savedThemeId = localStorage.getItem(`cims-desktop-theme-id-${loginId}`);
  if (savedThemeId) {
    if (savedThemeId === "custom" || colorThemes.value.some(t => t.id === savedThemeId)) {
      activeThemeId.value = savedThemeId;
    }
  } else {
    activeThemeId.value = "bloom";
  }

  const savedCustomTheme = localStorage.getItem(`cims-custom-theme-${loginId}`);
  if (savedCustomTheme) {
    try {
      customTheme.value = JSON.parse(savedCustomTheme);
    } catch (e) {
      console.error("Failed to parse custom theme:", e);
    }
  } else {
    customTheme.value = {
      bgColor: "#0f172a",
      taskbarBg: "rgba(15, 23, 42, 0.75)",
      panelBg: "rgba(30, 41, 59, 0.7)",
      sidebarBg: "rgba(15, 23, 42, 0.6)",
      accentColor: "#38bdf8",
    };
  }

  await fetchNotifications();
  notifIntervalId = setInterval(fetchNotifications, 10000);

  try {
    const apps: any = await invoke("get_installed_apps");
    installedApps.value = apps;
  } catch (err) {
    console.error("Failed to fetch installed apps:", err);
  }

  try {
    const shortcuts: any = await invoke("get_desktop_shortcuts");
    let idCounter = 10;
    for (const shortcut of shortcuts) {
      desktopShortcuts.value.push({
        id: idCounter++,
        label: shortcut.name,
        icon: getAppIcon(shortcut.name),
        iconUrl: shortcut.icon,
        color: "#ffffff",
        path: shortcut.path
      });
    }
    applySorting();
  } catch (err) {
    console.error("Failed to fetch desktop shortcuts:", err);
  }
});

onUnmounted(() => {
  window.removeEventListener("keydown", handleGlobalKeydown);
  if (notifIntervalId) {
    clearInterval(notifIntervalId);
  }
});
</script>

<template>
  <div class="windows-desktop-container" :class="[{ 'light-theme': !isDark }, `window-theme-${activeThemeId}`]"
    :style="customThemeStyles"
    @click="closeAllPanels" @contextmenu.prevent="showContextMenu($event)">
    <!-- Premium Vector Wallpaper -->
    <DesktopVectorWallpaper :pattern="activeVectorPattern" :is-dark="isDark" />
    <DesktopHighlightCard :is-dark="isDark" />

    <!-- Teacher screen overlay -->
    <TeacherScreen v-if="isTeacherSharing" :teacher-frame="teacherFrame" :chat-messages="chatMessages"
      :received-files="receivedFiles" :ws-status="wsStatus" @send-chat="sendChat" @send-file="handleSendFile" />

    <!-- Desktop Shortcut Grid -->
    <div class="desktop-shortcut-grid" @click.stop>
      <div v-for="shortcut in desktopShortcuts" :key="shortcut.id" class="desktop-icon-cell" :class="iconSizeClass"
        @dblclick="handleShortcutClick(shortcut)">
        <v-icon v-if="!shortcut.iconUrl" :icon="shortcut.icon" :color="shortcut.color === '#ffffff' && !isDark ? '#1e293b' : shortcut.color" class="mb-1"
          :size="computedIconSize" />
        <v-img v-else :src="shortcut.iconUrl" :width="computedIconSize" :height="computedIconSize" class="mb-1 rounded mx-auto"
          :transition="false" />
        <span class="icon-label">{{ shortcut.label }}</span>
      </div>
    </div>

    <!-- Custom Context Menu -->
    <div v-if="contextMenu.show" class="context-menu" :style="{ top: contextMenu.y + 'px', left: contextMenu.x + 'px' }"
      @click.stop>
      <div class="context-menu-item" @click="handleRefresh">
        <v-icon size="16" class="mr-2">mdi-refresh</v-icon>
        <span>Refresh</span>
      </div>

      <!-- View Submenu -->
      <div class="context-menu-item parent" @mouseenter="activeSubmenu = 'view'" @mouseleave="activeSubmenu = null">
        <v-icon size="16" class="mr-2">mdi-view-grid-outline</v-icon>
        <span>View</span>
        <v-icon size="14" class="ml-auto">mdi-chevron-right</v-icon>

        <div v-show="activeSubmenu === 'view'" class="submenu">
          <div class="context-menu-item" @click="setIconSize('large')">
            <v-icon size="16" class="mr-2" :color="iconSize === 'large' ? 'primary' : 'transparent'">mdi-check</v-icon>
            <span>Large icons</span>
          </div>
          <div class="context-menu-item" @click="setIconSize('medium')">
            <v-icon size="16" class="mr-2" :color="iconSize === 'medium' ? 'primary' : 'transparent'">mdi-check</v-icon>
            <span>Medium icons</span>
          </div>
          <div class="context-menu-item" @click="setIconSize('small')">
            <v-icon size="16" class="mr-2" :color="iconSize === 'small' ? 'primary' : 'transparent'">mdi-check</v-icon>
            <span>Small icons</span>
          </div>
        </div>
      </div>

      <!-- Sort by Submenu -->
      <div class="context-menu-item parent" @mouseenter="activeSubmenu = 'sort'" @mouseleave="activeSubmenu = null">
        <v-icon size="16" class="mr-2">mdi-sort-alphabetical-ascending</v-icon>
        <span>Sort by</span>
        <v-icon size="14" class="ml-auto">mdi-chevron-right</v-icon>

        <div v-show="activeSubmenu === 'sort'" class="submenu">
          <div class="context-menu-item" @click="setSortBy('name')">
            <v-icon size="16" class="mr-2" :color="sortBy === 'name' ? 'primary' : 'transparent'">mdi-check</v-icon>
            <span>Name</span>
          </div>
          <div class="context-menu-item" @click="setSortBy('default')">
            <v-icon size="16" class="mr-2" :color="sortBy === 'default' ? 'primary' : 'transparent'">mdi-check</v-icon>
            <span>Default</span>
          </div>
        </div>
      </div>

      <!-- Theme Submenu -->
      <div class="context-menu-item parent" @mouseenter="activeSubmenu = 'theme'" @mouseleave="activeSubmenu = null">
        <v-icon size="16" class="mr-2">mdi-palette</v-icon>
        <span>Personalize Theme</span>
        <v-icon size="14" class="ml-auto">mdi-chevron-right</v-icon>

        <div v-show="activeSubmenu === 'theme'" class="submenu">
          <div class="context-menu-item" @click="setDarkTheme(false); contextMenu.show = false">
            <v-icon size="16" class="mr-2" :color="!isDark ? 'primary' : 'transparent'">mdi-check</v-icon>
            <v-icon size="15" class="mr-2">mdi-white-balance-sunny</v-icon>
            <span>Light Mode</span>
          </div>
          <div class="context-menu-item" @click="setDarkTheme(true); contextMenu.show = false">
            <v-icon size="16" class="mr-2" :color="isDark ? 'primary' : 'transparent'">mdi-check</v-icon>
            <v-icon size="15" class="mr-2">mdi-weather-night</v-icon>
            <span>Dark Mode</span>
          </div>
          <v-divider class="my-1" />
          <div v-for="t in colorThemes" :key="t.id" class="context-menu-item" @click="changeColorTheme(t.id)">
            <v-icon size="16" class="mr-2" :color="activeThemeId === t.id ? 'primary' : 'transparent'">mdi-check</v-icon>
            <span class="d-flex align-center">
              <span class="color-dot mr-2" :style="{ backgroundColor: t.primaryColor }"></span>
              {{ t.name }}
            </span>
          </div>
          <v-divider class="my-1" />
          <div class="context-menu-item" @click="openPersonalizeModal">
            <v-icon size="16" class="mr-2">mdi-cog-outline</v-icon>
            <span>Customize...</span>
          </div>
        </div>
      </div>
    </div>

    <!-- Start Menu Panel -->
    <div v-if="startMenuOpen" class="start-menu-panel" @click.stop>
      <!-- Left sidebar icons -->
      <div class="start-sidebar">
        <div class="top-actions">
          <v-btn icon variant="text" size="small" class="sidebar-btn">
            <v-icon icon="mdi-menu" />
          </v-btn>
        </div>
        <div class="bottom-actions">
          <v-menu location="top end" :close-on-content-click="true">
            <template v-slot:activator="{ props }">
              <v-btn icon variant="text" size="small" class="sidebar-btn" v-bind="props">
                <v-icon icon="mdi-account" />
                <v-tooltip activator="parent" location="right">User Account</v-tooltip>
              </v-btn>
            </template>
            <v-list density="compact" class="user-account-menu">
              <v-list-item prepend-icon="mdi-account-circle-outline" @click="openProfileDialog">
                <v-list-item-title>My Profile</v-list-item-title>
              </v-list-item>
              <v-list-item prepend-icon="mdi-lock-reset" @click="openChangePasswordDialog">
                <v-list-item-title>Change Password</v-list-item-title>
              </v-list-item>
              <v-divider class="my-1" />
              <v-list-item prepend-icon="mdi-logout" @click="logout">
                <v-list-item-title>Logout</v-list-item-title>
              </v-list-item>
            </v-list>
          </v-menu>
          <v-btn icon variant="text" size="small" class="sidebar-btn"
            @click="handleShortcutClick({ id: 4, label: 'File Explorer', path: 'shell:Personal', color: '#ffb900', icon: 'mdi-folder-outline' })">
            <v-icon icon="mdi-folder-outline" />
            <v-tooltip activator="parent" location="right">Documents</v-tooltip>
          </v-btn>
          <v-btn icon variant="text" size="small" class="sidebar-btn"
            @click="actionCenterOpen = true; startMenuOpen = false">
            <v-icon icon="mdi-cog-outline" />
            <v-tooltip activator="parent" location="right">Settings</v-tooltip>
          </v-btn>
          <v-btn icon variant="text" size="small" class="sidebar-btn" @click="logout">
            <v-icon icon="mdi-power" />
            <v-tooltip activator="parent" location="right">Sign Out</v-tooltip>
          </v-btn>
        </div>
      </div>

      <!-- App List -->
      <div class="app-list-section">
        <div class="start-section-title">All Apps</div>
        <div class="app-list-scroll">
          <div v-for="app in installedApps" :key="app.name" class="app-list-item" @click="handleAppClick(app)">
            <div class="installed-app-icon-wrapper mr-3">
              <v-icon v-if="!app.icon" :icon="getAppIcon(app.name)" size="18" :color="!isDark ? '#1e293b' : '#ffffff'" />
              <v-img v-else :src="app.icon" width="18" height="18" class="rounded" :transition="false" />
            </div>
            <span class="app-item-name">{{ app.name }}</span>
          </div>
          <div v-if="!installedApps.length" class="no-apps-hint text-center py-4 text-caption opacity-60">
            No apps found
          </div>
        </div>
      </div>

      <!-- Pinned Tiles Grid -->
      <div class="pinned-tiles-section">
        <div class="start-section-title">Explore</div>
        <div class="tiles-grid">
          <div v-for="tile in pinnedTiles" :key="tile.id" class="tile-box" :class="`tile-${tile.size}`"
            :style="{ backgroundColor: tile.color }" @click="handleAppClick(tile)">
            <v-icon :icon="tile.icon" size="24" color="#ffffff" class="tile-icon" />
            <span class="tile-label" v-if="tile.size !== 'small'">{{ tile.title }}</span>
          </div>
        </div>
      </div>
    </div>

    <!-- Action Center Panel -->
    <div v-if="actionCenterOpen" class="action-center-panel" @click.stop>
      <div class="notifications-header">
        <span class="header-title">Notifications</span>
        <v-btn v-if="notifications.length > 0" variant="text" size="x-small" color="#0078d7"
          @click="clearNotifications">
          Clear all
        </v-btn>
      </div>

      <!-- Notifications List -->
      <div class="notifications-list-container">
        <div v-if="notifications.length === 0" class="no-notifications">
          No new notifications
        </div>
        <div v-else v-for="notif in notifications" :key="notif.id" class="notification-item"
          @click="dismissNotification(notif.id)">
          <div class="notif-top">
            <span class="notif-app">{{ notif.app }}</span>
            <span class="notif-time">{{ notif.time }}</span>
          </div>
          <div class="notif-title">{{ notif.title }}</div>
          <div class="notif-message">{{ notif.message }}</div>
        </div>
      </div>

      <!-- Quick Toggles -->
      <div class="quick-toggles-section">
        <div class="quick-toggles-grid mb-4">
          <div v-for="action in quickActions" :key="action.id" class="toggle-card" :class="{ active: action.active }"
            @click="toggleAction(action.id)">
            <v-icon :icon="action.icon" size="18" class="mb-1" />
            <span class="toggle-card-label">{{ action.label }}</span>
          </div>
        </div>

        <!-- Brightness Slider -->
        <div class="brightness-slider-container">
          <v-slider v-model="brightness" prepend-icon="mdi-brightness-6" hide-details density="compact" color="#0078d7"
            min="20" max="100" />
        </div>
      </div>
    </div>

    <!-- Bottom Taskbar -->
    <div class="taskbar-container" @click.stop>
      <div class="taskbar-left-group">
        <!-- Start Button -->
        <button class="taskbar-item start-button-win" :class="{ active: startMenuOpen }" @click="toggleStartMenu"
          aria-label="Start">
          <v-icon icon="mdi-microsoft-windows" size="20" />
        </button>

        <!-- Search Box -->
        <div class="taskbar-search-box">
          <v-icon icon="mdi-magnify" size="16" color="#a0a0a0" class="search-icon-left" />
          <input
            v-model="searchQuery"
            type="text"
            placeholder="Type here to search"
            class="search-input-field"
            @focus="startMenuOpen = false; actionCenterOpen = false; contextMenu.show = false"
            @keyup.enter="handleSearchEnter"
            @keydown.esc="searchQuery = ''"
          />
        </div>

        <!-- Windows Taskbar Search Results Popup -->
        <v-card v-if="searchQuery.trim().length > 0" class="win-search-results pa-2" rounded="0" border @click.stop>
          <div v-if="searchResults.length === 0" class="text-caption pa-2 opacity-70">
            No matching apps or modules found
          </div>
          <v-list v-else density="compact" class="pa-0 bg-transparent">
            <v-list-item
              v-for="item in searchResults"
              :key="item.key"
              @click="handleSearchSelect(item)"
            >
              <template #prepend>
                <v-icon size="18" class="mr-2">{{ item.icon || 'mdi-application-outline' }}</v-icon>
              </template>
              <v-list-item-title class="text-body-2">{{ item.label }}</v-list-item-title>
              <template #append>
                <span class="text-caption opacity-60">{{ item.kind }}</span>
              </template>
            </v-list-item>
          </v-list>
        </v-card>

        <!-- Pinned Taskbar Apps -->
        <button class="taskbar-item" aria-label="Task View">
          <v-icon icon="mdi-card-multiple-outline" size="18" />
        </button>
        <button class="taskbar-item" aria-label="File Explorer" @click="invoke('launch_app', { path: 'shell:Personal' })">
          <v-icon icon="mdi-folder" size="18" color="#ffb900" />
        </button>
        <button class="taskbar-item" aria-label="Microsoft Store">
          <v-icon icon="mdi-storefront" size="18" color="#0078d7" />
        </button>
        <button class="taskbar-item" aria-label="Microsoft Edge" @click="invoke('launch_app', { path: 'https://www.microsoft.com/edge' })">
          <v-icon icon="mdi-compass" size="18" color="#0078d7" />
        </button>
      </div>

      <div class="taskbar-right-group">
        <!-- System Tray Arrow -->
        <button class="taskbar-item mini-tray-item" aria-label="Show hidden icons">
          <v-icon icon="mdi-chevron-up" size="16" />
        </button>

        <!-- Minimize to Tray & Timer Strip -->
        <button
          class="taskbar-item mini-tray-item"
          title="Minimize to Tray & Timer Strip"
          aria-label="Minimize to Tray"
          @click.stop="invoke('minimize_to_timer_strip')"
        >
          <v-icon icon="mdi-window-minimize" size="16" />
        </button>

        <!-- Network Icon -->
        <button class="taskbar-item mini-tray-item" aria-label="Internet connection status">
          <v-icon icon="mdi-wifi" size="16" />
        </button>

        <!-- Volume Icon -->
        <button class="taskbar-item mini-tray-item" aria-label="Volume controls">
          <v-icon icon="mdi-volume-high" size="16" />
        </button>

        <!-- Battery Icon -->
        <button class="taskbar-item mini-tray-item" aria-label="Battery health status">
          <v-icon icon="mdi-battery-80" size="16" />
        </button>

        <!-- Lab Time Remaining -->
        <TaskbarSyncIndicator :ws-status="wsStatus" :is-dark="isDark" class="mr-2" />
        <v-chip
          v-if="formattedRemaining && authStore.user?.role_id === 4"
          size="small"
          variant="flat"
          :color="(remainingSeconds ?? 999) <= 300 ? 'error' : 'info'"
          prepend-icon="mdi-timer-outline"
          class="mr-2"
        >
          {{ formattedRemaining }}
        </v-chip>

        <!-- System Clock & Date -->
        <div class="taskbar-clock-time" aria-label="System clock">
          <div class="clock-time">{{ currentTime }}</div>
          <div class="clock-date">{{ currentDate }}</div>
        </div>

        <!-- Lab time warning snackbar -->
        <v-snackbar :model-value="Boolean(labWarning)" :timeout="8000" color="warning" location="top" @update:model-value="labWarning = ''">
          {{ labWarning }}
        </v-snackbar>

        <!-- Action Center Toggle -->
        <button class="taskbar-item action-center-toggle-btn" :class="{ active: actionCenterOpen }"
          @click="toggleActionCenter" aria-label="Action Center">
          <v-icon icon="mdi-bell-outline" size="16" />
        </button>

        <!-- Show Desktop Border Line -->
        <div class="show-desktop-bar" @click="closeAllPanels"></div>
      </div>
    </div>
    <!-- Desktop Watermark -->
    <div class="desktop-watermark">
      <div class="watermark-title">CIMS Pro OS</div>
      <div class="watermark-sub">Student Portal Edition</div>
    </div>

    <!-- Profile Dialog -->
    <v-dialog v-model="showProfileDialog" max-width="500px" :content-class="`window-theme-${activeThemeId}`">
      <v-card color="surface" class="border">
        <v-card-title class="d-flex align-center justify-space-between border-b pa-4">
          <div class="d-flex align-center">
            <v-icon color="primary" class="mr-2">mdi-account-circle-outline</v-icon>
            <span class="text-h6 font-weight-bold">My Student Profile</span>
          </div>
          <v-btn icon variant="text" size="small" @click="showProfileDialog = false">
            <v-icon>mdi-close</v-icon>
          </v-btn>
        </v-card-title>

        <v-card-text class="pa-4" style="max-height: 450px; overflow-y: auto;">
          <div v-if="loadingProfile" class="text-center py-6">
            <v-progress-circular indeterminate color="primary" />
          </div>
          <div v-else-if="profileError" class="text-center py-6 text-error">
            {{ profileError }}
          </div>
          <div v-else-if="studentProfile" class="d-flex flex-column">
            <!-- User avatar & basic info -->
            <div class="d-flex align-center mb-4 pa-2 border rounded" style="background: rgba(255, 255, 255, 0.02);">
              <v-avatar size="64" class="mr-4 border">
                <v-img :src="displayProfileAvatar" cover />
              </v-avatar>
              <div>
                <div class="text-h6 font-weight-bold text-cyan-accent-2">
                  {{ studentProfile.first_name }} {{ studentProfile.middle_name ? studentProfile.middle_name + ' ' : ''
                  }}{{
                  studentProfile.last_name }}
                </div>
                <div class="text-caption text-medium-emphasis">
                  Roll No: {{ studentProfile.student_code }}
                </div>
              </div>
            </div>

            <!-- Profile Details List -->
            <v-table density="compact" class="border rounded bg-transparent">
              <tbody>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2" style="width: 40%;">Course</td>
                  <td class="text-body-2 py-2">{{ studentProfile.course_name || 'N/A' }}</td>
                </tr>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2">Date of Birth</td>
                  <td class="text-body-2 py-2">{{ studentProfile.dob || 'N/A' }}</td>
                </tr>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2">Gender</td>
                  <td class="text-body-2 py-2">{{ studentProfile.gender || 'N/A' }}</td>
                </tr>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2">Father's Name</td>
                  <td class="text-body-2 py-2">{{ studentProfile.father_name || 'N/A' }}</td>
                </tr>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2">Mother's Name</td>
                  <td class="text-body-2 py-2">{{ studentProfile.mother_name || 'N/A' }}</td>
                </tr>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2">Phone</td>
                  <td class="text-body-2 py-2">{{ studentProfile.phone || 'N/A' }}</td>
                </tr>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2">WhatsApp</td>
                  <td class="text-body-2 py-2">{{ studentProfile.whatsapp || 'N/A' }}</td>
                </tr>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2">Aadhar No</td>
                  <td class="text-body-2 py-2">{{ studentProfile.aadhar_no || 'N/A' }}</td>
                </tr>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2">Register Date</td>
                  <td class="text-body-2 py-2">{{ studentProfile.register_date || 'N/A' }}</td>
                </tr>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2">Lab Hour</td>
                  <td class="text-body-2 py-2">{{ studentProfile.lab_hour || 'N/A' }}</td>
                </tr>
                <tr>
                  <td class="font-weight-medium text-caption opacity-60 py-2">Address</td>
                  <td class="text-body-2 py-2" style="white-space: pre-line;">{{ studentProfile.address || 'N/A' }} {{
                    studentProfile.pincode ? '(' + studentProfile.pincode + ')' : '' }}</td>
                </tr>
              </tbody>
            </v-table>
          </div>
        </v-card-text>

        <v-card-actions class="d-flex justify-end border-t pa-3">
          <v-btn color="primary" variant="flat" prepend-icon="mdi-close" @click="showProfileDialog = false">
            Close
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>

    <!-- Fees Dialog -->
    <v-dialog v-model="showFeesDialog" max-width="650px" :content-class="`window-theme-${activeThemeId}`">
      <v-card color="surface" class="border">
        <v-card-title class="d-flex align-center justify-space-between border-b pa-4">
          <div class="d-flex align-center">
            <v-icon color="primary" class="mr-2">mdi-cash-register</v-icon>
            <span class="text-h6 font-weight-bold">My Fee Details</span>
          </div>
          <v-btn icon variant="text" size="small" @click="showFeesDialog = false">
            <v-icon>mdi-close</v-icon>
          </v-btn>
        </v-card-title>

        <v-card-text class="pa-4" style="max-height: 480px; overflow-y: auto;">
          <div v-if="loadingFees" class="text-center py-6">
            <v-progress-circular indeterminate color="primary" />
          </div>
          <div v-else-if="feesError" class="text-center py-6 text-error">
            {{ feesError }}
          </div>
          <div v-else-if="studentFeeDetails" class="d-flex flex-column">
            <!-- Fee Summary Grid -->
            <div class="grid-summary-fees mb-4">
              <v-card variant="outlined" class="pa-3 border text-center" style="background: rgba(255, 255, 255, 0.01);">
                <div class="text-caption opacity-60">Total Fee</div>
                <div class="text-h6 font-weight-bold text-cyan-accent-2">₹{{ studentFeeDetails.summary.total_fees }}
                </div>
              </v-card>
              <v-card variant="outlined" class="pa-3 border text-center" style="background: rgba(255, 255, 255, 0.01);">
                <div class="text-caption opacity-60">Regular Fee</div>
                <div class="text-body-1 font-weight-bold">₹{{ studentFeeDetails.summary.regular_fee }}</div>
              </v-card>
              <v-card variant="outlined" class="pa-3 border text-center" style="background: rgba(255, 255, 255, 0.01);">
                <div class="text-caption opacity-60">Discount</div>
                <div class="text-body-1 font-weight-bold text-orange">₹{{ studentFeeDetails.summary.discount_value }}
                </div>
              </v-card>
              <v-card variant="outlined" class="pa-3 border text-center" style="background: rgba(255, 255, 255, 0.01);">
                <div class="text-caption opacity-60">Paid Amount</div>
                <div class="text-h6 font-weight-bold text-green">₹{{ studentFeeDetails.summary.total_paid }}</div>
              </v-card>
              <v-card variant="outlined" class="pa-3 border text-center" style="background: rgba(255, 255, 255, 0.01);">
                <div class="text-caption opacity-60">Balance Due</div>
                <div class="text-h6 font-weight-bold text-error">₹{{ studentFeeDetails.summary.remaining_balance }}
                </div>
              </v-card>
            </div>

            <div class="d-flex justify-space-between mb-4 text-caption px-1">
              <div><strong>Payment Schedule:</strong> {{ studentFeeDetails.summary.payment_schedule || 'N/A' }}</div>
              <div><strong>Next Due Date:</strong> {{ studentFeeDetails.summary.next_due_date || 'N/A' }}</div>
            </div>

            <!-- Payments History Table -->
            <div>
              <div class="text-subtitle-2 font-weight-bold mb-2">Payment History</div>
              <v-table density="compact" class="border rounded bg-transparent">
                <thead>
                  <tr>
                    <th class="text-left font-weight-bold py-2">Receipt No</th>
                    <th class="text-left font-weight-bold py-2">Date</th>
                    <th class="text-left font-weight-bold py-2">Mode</th>
                    <th class="text-left font-weight-bold py-2">Ref No</th>
                    <th class="text-right font-weight-bold py-2">Amount</th>
                  </tr>
                </thead>
                <tbody>
                  <tr v-if="!studentFeeDetails.payments.length">
                    <td colspan="5" class="text-center py-4 text-medium-emphasis">No payment history found.</td>
                  </tr>
                  <tr v-for="(p, index) in studentFeeDetails.payments" :key="index">
                    <td class="py-2">{{ p.receipt_no || 'N/A' }}</td>
                    <td class="py-2">{{ p.payment_date }}</td>
                    <td class="py-2">{{ p.payment_mode }}</td>
                    <td class="py-2">{{ p.reference_no || 'N/A' }}</td>
                    <td class="text-right py-2 font-weight-medium text-green">₹{{ p.amount }}</td>
                  </tr>
                </tbody>
              </v-table>
            </div>
          </div>
        </v-card-text>

        <v-card-actions class="d-flex justify-end border-t pa-3">
          <v-btn color="primary" variant="flat" prepend-icon="mdi-close" @click="showFeesDialog = false">
            Close
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>

    <!-- Info/Alert Dialog -->
    <v-dialog v-model="showAlertInfoDialog" max-width="400px" :content-class="`window-theme-${activeThemeId}`">
      <v-card color="surface" class="border">
        <v-card-title class="d-flex align-center justify-space-between border-b pa-4">
          <div class="d-flex align-center">
            <v-icon color="primary" class="mr-2">mdi-information-outline</v-icon>
            <span class="text-h6 font-weight-bold">{{ alertInfoTitle }}</span>
          </div>
          <v-btn icon variant="text" size="small" @click="showAlertInfoDialog = false">
            <v-icon>mdi-close</v-icon>
          </v-btn>
        </v-card-title>
        <v-card-text class="pa-4 text-body-1 text-center py-6">
          {{ alertInfoMessage }}
        </v-card-text>
        <v-card-actions class="d-flex justify-end border-t pa-3">
          <v-btn color="primary" variant="flat" prepend-icon="mdi-check" @click="showAlertInfoDialog = false">
            OK
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>

    <!-- Change Password Dialog -->
    <v-dialog v-model="showChangePasswordDialog" max-width="420px" :content-class="`window-theme-${activeThemeId}`">
      <v-card color="surface" class="border">
        <v-card-title class="d-flex align-center justify-space-between border-b pa-4">
          <div class="d-flex align-center">
            <v-icon color="primary" class="mr-2">mdi-lock-reset</v-icon>
            <span class="text-h6 font-weight-bold">Change Password</span>
          </div>
          <v-btn icon variant="text" size="small" @click="showChangePasswordDialog = false">
            <v-icon>mdi-close</v-icon>
          </v-btn>
        </v-card-title>

        <v-card-text class="pa-4">
          <v-text-field v-model="currentPassword" :type="showCurrentPassword ? 'text' : 'password'"
            label="Current Password" variant="outlined" density="compact" class="mb-3"
            prepend-inner-icon="mdi-lock-outline" :append-inner-icon="showCurrentPassword ? 'mdi-eye-off' : 'mdi-eye'"
            @click:append-inner="showCurrentPassword = !showCurrentPassword" hide-details="auto"
            :disabled="changingPassword" />

          <v-text-field v-model="newPassword" :type="showNewPassword ? 'text' : 'password'" label="New Password"
            variant="outlined" density="compact" class="mb-3" prepend-inner-icon="mdi-lock-plus-outline"
            :append-inner-icon="showNewPassword ? 'mdi-eye-off' : 'mdi-eye'"
            @click:append-inner="showNewPassword = !showNewPassword" hide-details="auto" :disabled="changingPassword" />

          <v-text-field v-model="confirmPassword" :type="showNewPassword ? 'text' : 'password'"
            label="Confirm New Password" variant="outlined" density="compact"
            prepend-inner-icon="mdi-lock-check-outline" hide-details="auto" :disabled="changingPassword"
            @keydown.enter="handleChangePassword" />

          <div v-if="changePasswordError" class="text-caption text-error mt-3 pl-1">
            {{ changePasswordError }}
          </div>
          <div v-if="changePasswordSuccess" class="text-caption text-success mt-3 pl-1">
            {{ changePasswordSuccess }}
          </div>
        </v-card-text>

        <v-card-actions class="d-flex justify-space-between border-t pa-3">
          <v-btn variant="text" prepend-icon="mdi-close" @click="showChangePasswordDialog = false">
            Cancel
          </v-btn>
          <v-btn color="primary" variant="flat" prepend-icon="mdi-check" :loading="changingPassword"
            @click="handleChangePassword">
            Update Password
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>

    <!-- Login History Dialog -->
    <v-dialog v-model="showHistoryDialog" max-width="760px" scrollable :content-class="`window-theme-${activeThemeId}`" :transition="false">
      <v-card color="surface" class="border d-flex flex-column" style="max-height: 85vh;">
        <v-card-title class="d-flex align-center justify-space-between border-b px-4 py-2 flex-shrink-0">
          <div class="d-flex align-center">
            <v-icon color="primary" size="20" class="mr-2">mdi-history</v-icon>
            <span class="text-subtitle-1 font-weight-bold">User Login History</span>
          </div>
          <v-btn icon variant="text" size="x-small" @click="showHistoryDialog = false">
            <v-icon size="18">mdi-close</v-icon>
          </v-btn>
        </v-card-title>

        <v-card-text class="pa-3" style="overflow: hidden;">
          <div v-if="loadingHistory" class="text-center py-6">
            <v-progress-circular indeterminate color="primary" />
          </div>
          <div v-else-if="historyError" class="text-center py-6 text-error">
            {{ historyError }}
          </div>
          <div v-else class="d-flex flex-column">
            <!-- Filter Search Input -->
            <v-text-field
              v-model="historySearch"
              density="compact"
              variant="outlined"
              placeholder="Search by PC, user, IP or date..."
              prepend-inner-icon="mdi-magnify"
              hide-details
              class="mb-2 flex-shrink-0"
              clearable
              @update:model-value="historyPage = 1"
            />

            <!-- Slim Table -->
            <v-table density="compact" fixed-header height="320px" class="slim-history-table border rounded bg-transparent">
              <thead>
                <tr>
                  <th class="text-left font-weight-bold text-medium-emphasis">PC Name</th>
                  <th class="text-left font-weight-bold text-medium-emphasis">OS User</th>
                  <th class="text-left font-weight-bold text-medium-emphasis">IP Address</th>
                  <th class="text-left font-weight-bold text-medium-emphasis">Login Time</th>
                  <th class="text-left font-weight-bold text-medium-emphasis">Logout Time</th>
                  <th class="text-right font-weight-bold text-medium-emphasis">Usage</th>
                </tr>
              </thead>
              <tbody>
                <tr v-if="!paginatedHistory.length">
                  <td colspan="6" class="text-center py-4 text-medium-emphasis">No login history found.</td>
                </tr>
                <tr v-for="log in paginatedHistory" :key="log.id">
                  <td class="font-weight-medium">{{ log.pc_name }}</td>
                  <td>{{ log.pc_user_name }}</td>
                  <td>{{ log.ip_address }}</td>
                  <td class="text-medium-emphasis">{{ formatDateTime(log.login_at) }}</td>
                  <td class="text-medium-emphasis">{{ formatDateTime(log.logout_at) }}</td>
                  <td class="text-right font-weight-bold text-primary">{{ log.usage_minute }} min</td>
                </tr>
              </tbody>
            </v-table>

            <!-- Custom Pagination -->
            <div class="d-flex align-center justify-space-between mt-2 px-1">
              <div class="text-caption opacity-60">
                Showing {{ filteredHistory.length === 0 ? 0 : (historyPage - 1) * historyItemsPerPage + 1 }} to {{ Math.min(historyPage * historyItemsPerPage, filteredHistory.length) }} of {{ filteredHistory.length }} entries
              </div>
              <div class="d-flex align-center gap-1">
                <v-btn
                  icon="mdi-chevron-left"
                  variant="text"
                  size="x-small"
                  :disabled="historyPage <= 1"
                  @click="historyPage--"
                />
                <span class="text-caption font-weight-bold mx-1">Page {{ historyPage }} of {{ totalHistoryPages }}</span>
                <v-btn
                  icon="mdi-chevron-right"
                  variant="text"
                  size="x-small"
                  :disabled="historyPage >= totalHistoryPages"
                  @click="historyPage++"
                />
              </div>
            </div>
          </div>
        </v-card-text>

        <v-card-actions class="d-flex justify-space-between border-t px-3 py-2">
          <v-btn size="small" variant="text" prepend-icon="mdi-close" @click="showHistoryDialog = false">
            Close
          </v-btn>
          <v-btn size="small" color="primary" variant="flat" prepend-icon="mdi-refresh" @click="openHistoryDialog">
            Refresh
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>

    <!-- Personalization Dialog -->
    <v-dialog v-model="showPersonalizeDialog" max-width="640px" scrollable :content-class="`window-theme-${activeThemeId}`" :transition="false">
      <v-card color="surface" class="border" rounded="sm">
        <v-card-title class="d-flex align-center justify-space-between border-b px-4 py-3">
          <div class="d-flex align-center">
            <v-icon color="primary" size="20" class="mr-2">mdi-palette</v-icon>
            <span class="text-subtitle-1 font-weight-bold">Customize Desktop Colors</span>
          </div>
          <v-btn icon variant="text" size="small" @click="cancelPersonalizeModal">
            <v-icon size="18">mdi-close</v-icon>
          </v-btn>
        </v-card-title>

        <v-card-text class="pa-4">
          <!-- Appearance Mode (Light / Dark) -->
          <div class="d-flex align-center justify-space-between mb-4 pa-2 border rounded-sm">
            <div>
              <div class="text-body-2 font-weight-bold">Appearance Mode</div>
              <div class="text-caption text-medium-emphasis">Switch between Light and Dark Windows UI</div>
            </div>
            <div class="d-flex ga-2">
              <v-btn
                size="small"
                :variant="!isDark ? 'flat' : 'outlined'"
                :color="!isDark ? 'primary' : undefined"
                prepend-icon="mdi-white-balance-sunny"
                @click="setDarkTheme(false)"
              >
                Light
              </v-btn>
              <v-btn
                size="small"
                :variant="isDark ? 'flat' : 'outlined'"
                :color="isDark ? 'primary' : undefined"
                prepend-icon="mdi-weather-night"
                @click="setDarkTheme(true)"
              >
                Dark
              </v-btn>
            </div>
          </div>

          <!-- Live Mini Desktop Preview -->
          <div class="mb-4">
            <div class="text-caption text-medium-emphasis font-weight-bold mb-1 text-uppercase">Live Preview</div>
            <div
              class="theme-preview-box border"
              :style="{ backgroundColor: previewThemePalette.bgColor }"
            >
              <DesktopVectorWallpaper :pattern="activeVectorPattern" :is-dark="isDark" />
              <div class="preview-desktop-icons">
                <div class="preview-icon-dot"></div>
                <div class="preview-icon-dot"></div>
              </div>
              <div class="preview-start-panel" :style="{ backgroundColor: previewThemePalette.panelBg }">
                <div class="preview-start-sidebar" :style="{ backgroundColor: previewThemePalette.sidebarBg }"></div>
                <div class="preview-start-tiles">
                  <div class="preview-tile" :style="{ backgroundColor: previewThemePalette.accentColor }"></div>
                  <div class="preview-tile preview-tile-muted"></div>
                </div>
              </div>
              <div class="preview-taskbar" :style="{ backgroundColor: previewThemePalette.taskbarBg }">
                <div class="preview-start-btn" :style="{ backgroundColor: previewThemePalette.accentColor }"></div>
                <div class="preview-taskbar-pill"></div>
                <div class="preview-taskbar-clock"></div>
              </div>
            </div>
          </div>

          <!-- Preset Theme Cards -->
          <div class="mb-4">
            <div class="text-caption text-medium-emphasis font-weight-bold mb-2 text-uppercase">Theme Presets</div>
            <v-row dense>
              <v-col v-for="t in colorThemes" :key="t.id" cols="6" sm="4">
                <v-card
                  variant="outlined"
                  class="pa-2 d-flex align-center justify-space-between cursor-pointer"
                  :class="activeThemeId === t.id ? 'border-primary bg-surface-variant' : ''"
                  rounded="sm"
                  @click="selectThemeInModal(t.id)"
                >
                  <div class="d-flex align-center" style="min-width: 0;">
                    <div class="preset-swatch mr-2">
                      <span :style="{ backgroundColor: t.primaryColor }"></span>
                      <span :style="{ backgroundColor: t.secondaryColor }"></span>
                    </div>
                    <span class="text-body-2 font-weight-medium text-truncate">{{ t.name }}</span>
                  </div>
                  <div class="d-flex align-center ga-1">
                    <v-icon v-if="t.vectorPattern" size="13" color="medium-emphasis" title="Vector Theme">mdi-vector-polygon</v-icon>
                    <v-icon v-if="activeThemeId === t.id" color="primary" size="16">mdi-check-circle</v-icon>
                  </div>
                </v-card>
              </v-col>
              <v-col cols="6" sm="4">
                <v-card
                  variant="outlined"
                  class="pa-2 d-flex align-center justify-space-between cursor-pointer"
                  :class="activeThemeId === 'custom' ? 'border-primary bg-surface-variant' : ''"
                  rounded="sm"
                  @click="selectThemeInModal('custom')"
                >
                  <div class="d-flex align-center" style="min-width: 0;">
                    <div class="preset-swatch mr-2">
                      <span :style="{ backgroundColor: customTheme.bgColor }"></span>
                      <span :style="{ backgroundColor: customTheme.accentColor }"></span>
                    </div>
                    <span class="text-body-2 font-weight-medium text-truncate">Custom</span>
                  </div>
                  <v-icon v-if="activeThemeId === 'custom'" color="primary" size="16">mdi-check-circle</v-icon>
                </v-card>
              </v-col>
            </v-row>
          </div>

          <!-- Custom Color Settings -->
          <div v-if="activeThemeId === 'custom'" class="border-t pt-3">
            <div class="d-flex align-center justify-space-between mb-2">
              <span class="text-caption text-medium-emphasis font-weight-bold text-uppercase">Custom Colors</span>
              <v-btn
                size="x-small"
                variant="text"
                color="secondary"
                prepend-icon="mdi-restore"
                @click="resetCustomThemeDefaults"
              >
                Reset Defaults
              </v-btn>
            </div>
            <v-row dense>
              <v-col v-for="field in customThemeFields" :key="field.key" cols="12" sm="6">
                <div class="border rounded-sm pa-2">
                  <div class="text-caption font-weight-medium mb-1">{{ field.label }}</div>
                  <div class="d-flex align-center ga-2">
                    <label class="color-picker-swatch border">
                      <input v-model="customTheme[field.key]" type="color" />
                    </label>
                    <v-text-field
                      v-model="customTheme[field.key]"
                      :rules="[hexColorRule]"
                      maxlength="7"
                      density="compact"
                      variant="outlined"
                      hide-details="auto"
                      placeholder="#004b87"
                      class="flex-grow-1"
                    />
                  </div>
                </div>
              </v-col>
            </v-row>
          </div>
        </v-card-text>

        <v-card-actions class="d-flex justify-space-between border-t px-4 py-3">
          <v-btn color="error" variant="text" prepend-icon="mdi-close" @click="cancelPersonalizeModal">
            Cancel
          </v-btn>
          <v-btn
            color="primary"
            variant="flat"
            prepend-icon="mdi-content-save"
            :disabled="!isCustomThemeValid"
            @click="saveCustomThemeSettings"
          >
            Save & Apply
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>
    <!-- Student Examinations Center Component -->
    <StudentExaminations v-model="showExaminationsCenter" :default-tab="examCenterDefaultTab" />
    <TechVocabularyDialog v-model="showVocabularyDialog" />
    <TeacherAttendanceDialog v-model="showTeacherAttendance" />
    <TeacherAccountsDialog v-model="showTeacherAccounts" />
    <TeacherQuestionsDialog v-model="showTeacherQuestions" />
  </div>
</template>

<style scoped>
.windows-desktop-container {
  width: 100vw;
  height: 100vh;
  position: relative;
  background-color: #004b87;
  /* Windows 10 flat blue background */
  overflow: hidden;
  user-select: none;
  font-family: "Segoe UI", -apple-system, BlinkMacSystemFont, Roboto, sans-serif;
}

.color-dot {
  display: inline-block;
  width: 10px;
  height: 10px;
  border-radius: 50%;
  border: 1px solid rgba(255, 255, 255, 0.2);
}

/* Personalize Desktop Colors Modal */
.theme-preview-box {
  position: relative;
  height: 112px;
  border-radius: 4px;
  overflow: hidden;
}

.preview-desktop-icons {
  position: absolute;
  top: 10px;
  left: 10px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.preview-icon-dot {
  width: 14px;
  height: 14px;
  border-radius: 2px;
  background-color: rgba(255, 255, 255, 0.85);
}

.preview-start-panel {
  position: absolute;
  left: 10px;
  bottom: 22px;
  width: 128px;
  height: 68px;
  display: flex;
  border: 1px solid rgba(255, 255, 255, 0.16);
  z-index: 1;
}

.preview-start-sidebar {
  width: 24px;
  height: 100%;
}

.preview-start-tiles {
  flex: 1;
  padding: 8px;
  display: flex;
  gap: 6px;
  align-items: flex-start;
}

.preview-tile {
  width: 36px;
  height: 26px;
  border-radius: 2px;
}

.preview-tile-muted {
  background-color: rgba(255, 255, 255, 0.18);
}

.preview-taskbar {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  height: 22px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 8px;
  border-top: 1px solid rgba(255, 255, 255, 0.14);
  z-index: 1;
}

.preview-start-btn {
  width: 14px;
  height: 12px;
  border-radius: 2px;
}

.preview-taskbar-pill {
  width: 48px;
  height: 10px;
  border-radius: 2px;
  background-color: rgba(255, 255, 255, 0.2);
}

.preview-taskbar-clock {
  width: 26px;
  height: 8px;
  border-radius: 2px;
  background-color: rgba(255, 255, 255, 0.65);
}

.preset-swatch {
  display: flex;
  width: 22px;
  height: 22px;
  border-radius: 3px;
  overflow: hidden;
  border: 1px solid rgba(255, 255, 255, 0.25);
  flex-shrink: 0;
}

.preset-swatch span {
  flex: 1;
  height: 100%;
}

.color-picker-swatch {
  width: 36px;
  height: 36px;
  border-radius: 4px;
  overflow: hidden;
  cursor: pointer;
  flex-shrink: 0;
  display: block;
}

.color-picker-swatch input[type="color"] {
  width: 48px;
  height: 48px;
  margin: -6px;
  padding: 0;
  border: none;
  cursor: pointer;
  background: transparent;
}

/* Desktop Shortcuts Grid */
.desktop-shortcut-grid {
  position: absolute;
  left: 8px;
  top: 8px;
  bottom: 56px;
  display: flex;
  flex-direction: column;
  flex-wrap: wrap;
  align-content: flex-start;
  gap: 12px;
  z-index: 1;
}

.desktop-icon-cell {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  text-align: center;
  cursor: default;
  border: 1px solid transparent;
  padding: 4px;
}

.desktop-icon-cell.size-small {
  width: 66px;
  height: 66px;
}

.desktop-icon-cell.size-medium {
  width: 76px;
  height: 76px;
}

.desktop-icon-cell.size-large {
  width: 88px;
  height: 88px;
}

.desktop-icon-cell:hover {
  background-color: rgba(255, 255, 255, 0.1);
  border-color: rgba(255, 255, 255, 0.2);
}

.desktop-icon-cell:focus,
.desktop-icon-cell:focus-visible {
  background-color: rgba(56, 189, 248, 0.22);
  border-color: #38bdf8;
  outline: 1px solid #38bdf8;
}

.taskbar-item:focus-visible {
  outline: 2px solid #38bdf8;
  outline-offset: -2px;
}

.icon-label {
  color: #ffffff;
  font-size: 11px;
  line-height: 1.2;
  text-shadow: 1px 1px 2px #000000;
  display: -webkit-box;
  line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
  text-align: center;
  width: 100%;
}

/* Taskbar (Windows 10 Metro Style) */
.taskbar-container {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  height: 40px;
  background-color: #101010;
  /* Solid flat dark theme */
  border-top: 1px solid #202020;
  display: flex;
  justify-content: space-between;
  align-items: center;
  z-index: 10;
}

.taskbar-left-group,
.taskbar-right-group {
  display: flex;
  height: 100%;
  align-items: center;
}

.taskbar-item {
  height: 100%;
  padding: 0 12px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: transparent;
  border: none;
  cursor: default;
  outline: none;
}

.taskbar-item:hover {
  background-color: rgba(255, 255, 255, 0.1);
}

.taskbar-item:active,
.taskbar-item.active {
  background-color: rgba(255, 255, 255, 0.15);
}

.start-button-win:hover {
  background-color: rgba(255, 255, 255, 0.1);
}

.start-button-win:hover .v-icon {
  color: #0078d7 !important;
}

.active-app-indicator {
  border-bottom: 2px solid #0078d7;
}

/* Taskbar Search Box */
.win-search-results {
  position: fixed;
  bottom: 42px;
  left: 48px;
  width: 300px;
  max-height: 340px;
  overflow-y: auto;
  z-index: 2500;
  background-color: #1f1f1f !important;
  color: #ffffff;
}

.taskbar-search-box {
  display: flex;
  align-items: center;
  background-color: #2b2b2b;
  border: 1px solid transparent;
  height: 32px;
  width: 200px;
  margin: 0 8px;
  padding: 0 8px;
}

.taskbar-search-box:hover {
  border-color: #555555;
  background-color: #333333;
}

.taskbar-search-box:focus-within {
  background-color: #ffffff;
  border-color: var(--win-theme-secondary, #0078d7);
}

.taskbar-search-box:focus-within .search-icon-left {
  color: var(--win-theme-secondary, #0078d7) !important;
}

.taskbar-search-box:focus-within .search-input-field {
  color: #000000;
}

.search-icon-left {
  margin-right: 6px;
}

.search-input-field {
  border: none;
  background: transparent;
  outline: none;
  width: 100%;
  color: #ffffff;
  font-size: 12px;
}

/* System Tray right items */
.mini-tray-item {
  padding: 0 8px;
}

.taskbar-clock-time {
  display: flex;
  flex-direction: column;
  justify-content: center;
  align-items: center;
  height: 100%;
  padding: 0 8px;
  color: #ffffff;
  font-size: 11px;
  line-height: 1.2;
}

.taskbar-clock-time:hover {
  background-color: rgba(255, 255, 255, 0.1);
}

.show-desktop-bar {
  width: 5px;
  height: 100%;
  border-left: 1px solid #333333;
  margin-left: 4px;
}

.show-desktop-bar:hover {
  background-color: rgba(255, 255, 255, 0.1);
}

/* Start Menu Panel (Windows 10 Flat Style) */
.start-menu-panel {
  position: absolute;
  left: 0;
  bottom: 40px;
  width: 640px;
  height: 540px;
  background-color: #1f1f1f;
  /* Flat dark gray */
  border: 1px solid #3d3d3d;
  z-index: 9;
  display: flex;
}

.start-sidebar {
  width: 48px;
  background-color: #1a1a1a;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  height: 100%;
  padding: 4px 0;
}

.sidebar-btn {
  margin: 4px auto;
  border-radius: 0;
}

.sidebar-btn:hover {
  background-color: rgba(255, 255, 255, 0.1);
}

.user-account-menu {
  border: 1px solid #3d3d3d;
  min-width: 200px;
}

.user-account-menu .v-list-item {
  color: #ffffff;
  font-size: 13px;
}

.user-account-menu .v-list-item:hover {
  background-color: rgba(255, 255, 255, 0.1);
}

/* Start App List */
.app-list-section {
  width: 240px;
  border-right: 1px solid #2d2d2d;
  display: flex;
  flex-direction: column;
  padding: 12px 0 12px 12px;
}

.start-section-title {
  color: #ffffff;
  font-size: 11px;
  font-weight: 600;
  text-transform: uppercase;
  margin-bottom: 8px;
  letter-spacing: 0.5px;
  opacity: 0.6;
}

.app-list-scroll {
  flex-grow: 1;
  overflow-y: auto;
}

.app-list-item {
  display: flex;
  align-items: center;
  padding: 6px 8px;
  color: #ffffff;
  font-size: 12px;
  cursor: default;
}

.installed-app-icon-wrapper {
  width: 18px;
  height: 18px;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.app-list-item:hover {
  background-color: rgba(255, 255, 255, 0.1);
}

/* Start Pinned Tiles */
.pinned-tiles-section {
  flex-grow: 1;
  display: flex;
  flex-direction: column;
  padding: 12px 16px;
  overflow-y: auto;
}

.tiles-grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  grid-auto-rows: 90px;
  gap: 8px;
  flex-grow: 1;
}

.tile-box {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  border: 1px solid transparent;
  cursor: default;
  padding: 8px;
  text-align: center;
  box-sizing: border-box;
}

.tile-box:hover {
  border-color: rgba(255, 255, 255, 0.4);
}

.tile-icon {
  margin-bottom: 6px;
}

.tile-label {
  color: #ffffff;
  font-size: 11px;
  line-height: 1.2;
  word-break: break-word;
}

/* Tile sizes */
.tile-medium {
  grid-column: span 1;
  grid-row: span 1;
}

.tile-small {
  grid-column: span 1;
  grid-row: span 1;
  height: 44px;
  align-self: start;
}

.tile-large {
  grid-column: span 2;
  grid-row: span 2;
}

/* Action Center Panel */
.action-center-panel {
  position: absolute;
  right: 0;
  top: 0;
  bottom: 40px;
  width: 360px;
  background-color: #1f1f1f;
  /* Flat dark gray */
  border-left: 1px solid #3d3d3d;
  z-index: 9;
  display: flex;
  flex-direction: column;
}

.notifications-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px;
  border-bottom: 1px solid #2d2d2d;
}

.header-title {
  color: #ffffff;
  font-size: 14px;
  font-weight: 600;
}

.notifications-list-container {
  flex-grow: 1;
  overflow-y: auto;
  padding: 12px;
}

.no-notifications {
  color: rgba(255, 255, 255, 0.4);
  font-size: 12px;
  text-align: center;
  margin-top: 40px;
}

.notification-item {
  background-color: #292929;
  padding: 12px;
  margin-bottom: 8px;
  border-left: 4px solid var(--win-theme-secondary, #0078d7);
  cursor: pointer;
}

.notification-item:hover {
  background-color: #333333;
}

.notif-top {
  display: flex;
  justify-content: space-between;
  font-size: 10px;
  color: rgba(255, 255, 255, 0.5);
  margin-bottom: 4px;
}

.notif-title {
  color: #ffffff;
  font-size: 12px;
  font-weight: 600;
  margin-bottom: 2px;
}

.notif-message {
  color: rgba(255, 255, 255, 0.85);
  font-size: 11px;
  line-height: 1.3;
}

/* Quick Toggles (Bottom of Action Center) */
.quick-toggles-section {
  background-color: #181818;
  padding: 16px;
  border-top: 1px solid #2d2d2d;
}

.quick-toggles-grid {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 4px;
}

.toggle-card {
  background-color: #2a2a2a;
  height: 60px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  text-align: center;
  color: #ffffff;
  cursor: default;
  border: 1px solid transparent;
}

.toggle-card:hover {
  background-color: #3a3a3a;
  border-color: rgba(255, 255, 255, 0.2);
}

.toggle-card.active {
  background-color: var(--win-theme-secondary, #0078d7);
}

.toggle-card-label {
  font-size: 9px;
  line-height: 1.1;
  display: block;
  padding: 0 2px;
}

/* Scrollbar styling */
.app-list-scroll::-webkit-scrollbar,
.pinned-tiles-section::-webkit-scrollbar,
.notifications-list-container::-webkit-scrollbar {
  width: 4px;
}

.app-list-scroll::-webkit-scrollbar-thumb,
.pinned-tiles-section::-webkit-scrollbar-thumb,
.notifications-list-container::-webkit-scrollbar-thumb {
  background-color: rgba(255, 255, 255, 0.2);
}

/* Responsive adjust for layout sizing */
@media (max-width: 1366px) {
  .start-menu-panel {
    width: 580px;
    height: 480px;
  }

  .tiles-grid {
    grid-auto-rows: 80px;
  }
}

@media (min-width: 2560px) {
  .start-menu-panel {
    width: 800px;
    height: 700px;
  }

  .taskbar-container {
    height: 52px;
  }

  .action-center-panel {
    width: 450px;
    bottom: 52px;
  }

  .desktop-shortcut-grid {
    gap: 20px;
    bottom: 72px;
  }
}

/* ---------- Light theme overrides ---------- */
.windows-desktop-container.light-theme {
  background-color: #e2ebf0;
}

.windows-desktop-container.light-theme .icon-label {
  color: #1a1a1a;
  text-shadow: 1px 1px 1px rgba(255, 255, 255, 0.8);
}

.windows-desktop-container.light-theme .taskbar-container {
  background-color: #dce1eb;
  border-top: 1px solid rgba(0, 0, 0, 0.1);
}

.windows-desktop-container.light-theme .taskbar-item:hover {
  background-color: rgba(0, 0, 0, 0.05);
}

.windows-desktop-container.light-theme .taskbar-item .v-icon,
.windows-desktop-container.light-theme .clock-time,
.windows-desktop-container.light-theme .clock-date {
  color: #1a1a1a !important;
}

.windows-desktop-container.light-theme .taskbar-search-box {
  background-color: rgba(0, 0, 0, 0.05);
}

.windows-desktop-container.light-theme .taskbar-search-box:hover {
  border-color: rgba(0, 0, 0, 0.2);
}

.windows-desktop-container.light-theme .search-input-field {
  color: #1a1a1a;
}

.windows-desktop-container.light-theme .search-input-field::placeholder {
  color: rgba(0, 0, 0, 0.55);
}

.windows-desktop-container.light-theme .search-icon-left {
  color: #334155 !important;
}

.windows-desktop-container.light-theme .start-menu-panel,
.windows-desktop-container.light-theme .action-center-panel {
  background-color: #f0f4f8;
  border-color: rgba(0, 0, 0, 0.1);
}

.windows-desktop-container.light-theme .start-sidebar {
  background-color: #e3e8f0;
}

.windows-desktop-container.light-theme .start-sidebar .sidebar-btn {
  color: #1a1a1a !important;
}

.windows-desktop-container.light-theme .start-sidebar .sidebar-btn:hover {
  background-color: rgba(0, 0, 0, 0.05);
}

.windows-desktop-container.light-theme .app-list-item,
.windows-desktop-container.light-theme .start-section-title,
.windows-desktop-container.light-theme .app-item-name {
  color: #1a1a1a !important;
}

.windows-desktop-container.light-theme .app-list-item:hover {
  background-color: rgba(0, 0, 0, 0.05);
}

.windows-desktop-container.light-theme .notifications-header .header-title,
.windows-desktop-container.light-theme .no-notifications {
  color: #1a1a1a !important;
}

.windows-desktop-container.light-theme .notification-item {
  background-color: rgba(0, 0, 0, 0.03);
}

.windows-desktop-container.light-theme .notif-title,
.windows-desktop-container.light-theme .notif-app,
.windows-desktop-container.light-theme .notif-message {
  color: #1a1a1a !important;
}

.windows-desktop-container.light-theme .quick-toggles-section {
  background-color: #e3e8f0;
}

.windows-desktop-container.light-theme .toggle-card {
  background-color: rgba(0, 0, 0, 0.04);
  color: #1a1a1a;
}

.windows-desktop-container.light-theme .toggle-card.active {
  background-color: var(--win-theme-secondary, #0078d7);
  color: #ffffff;
}

.windows-desktop-container.light-theme .toggle-card.active .v-icon {
  color: #ffffff !important;
}

.windows-desktop-container.light-theme .brightness-slider-container :deep(.v-icon) {
  color: #1a1a1a !important;
}

/* ---------- Context Menu ---------- */
.context-menu {
  position: absolute;
  background: #101422;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 6px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.4);
  padding: 4px 0;
  z-index: 999;
  min-width: 140px;
  display: flex;
  flex-direction: column;
}

.windows-desktop-container.light-theme .context-menu {
  background: #f0f4f8;
  border: 1px solid rgba(0, 0, 0, 0.1);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
}

.context-menu-item {
  display: flex;
  align-items: center;
  padding: 6px 12px;
  cursor: pointer;
  font-size: 0.75rem;
  color: #fff;
  position: relative;
  white-space: nowrap;
}

.windows-desktop-container.light-theme .context-menu-item {
  color: #1a1a1a;
}

.context-menu-item:hover {
  background: rgba(255, 255, 255, 0.08);
}

.windows-desktop-container.light-theme .context-menu-item:hover {
  background: rgba(0, 0, 0, 0.05);
}

/* Submenu container */
.context-menu-item.parent {
  display: flex;
}

.submenu {
  position: absolute;
  left: 98%;
  top: 0;
  background: #101422;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 6px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.4);
  padding: 4px 0;
  min-width: 120px;
  display: flex;
  flex-direction: column;
  z-index: 1000;
}

.windows-desktop-container.light-theme .submenu {
  background: #f0f4f8;
  border: 1px solid rgba(0, 0, 0, 0.1);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
}

/* ---------- Desktop Watermark ---------- */
.desktop-watermark {
  position: absolute;
  right: 24px;
  bottom: 74px;
  text-align: right;
  pointer-events: none;
  opacity: 0.25;
  z-index: 2;
  user-select: none;
}

.watermark-title {
  font-size: 0.9rem;
  font-weight: 600;
  color: #ffffff;
}

.watermark-sub {
  font-size: 0.7rem;
  color: rgba(255, 255, 255, 0.8);
}

.windows-desktop-container.light-theme .watermark-title {
  color: #000000;
}

.windows-desktop-container.light-theme .watermark-sub {
  color: rgba(0, 0, 0, 0.6);
}

/* ---------- Fees Summary Grid ---------- */
.grid-summary-fees {
  display: grid;
  grid-template-columns: repeat(5, 1fr);
  gap: 8px;
}

@media (max-width: 600px) {
  .grid-summary-fees {
    grid-template-columns: repeat(2, 1fr);
  }
}

/* ---------- Custom Theme Support ---------- */
.window-theme-custom {
  background-color: var(--custom-bg-color, #004b87) !important;
}
.window-theme-custom .taskbar-container {
  background-color: var(--custom-taskbar-bg, #0c2a45) !important;
}
.window-theme-custom .start-menu-panel,
.window-theme-custom .action-center-panel {
  background-color: var(--custom-panel-bg, #10385c) !important;
}
.window-theme-custom .start-sidebar {
  background-color: var(--custom-sidebar-bg, #0c2a45) !important;
}
.window-theme-custom .toggle-card.active {
  background-color: var(--custom-accent-color, #0078d7) !important;
}
.window-theme-custom .notification-item {
  border-left-color: var(--custom-accent-color, #0078d7) !important;
}
.window-theme-custom .text-primary,
.window-theme-custom .v-btn.text-primary,
.window-theme-custom .v-icon.text-primary {
  color: var(--custom-accent-color, #0078d7) !important;
}
.window-theme-custom .bg-primary,
.window-theme-custom .v-btn.bg-primary {
  background-color: var(--custom-accent-color, #0078d7) !important;
  color: #ffffff !important;
}
.window-theme-custom .v-progress-circular {
  color: var(--custom-accent-color, #0078d7) !important;
}
.window-theme-custom:not(.light-theme) .v-card {
  background-color: var(--custom-panel-bg, #10385c) !important;
  color: #ffffff !important;
}
</style>
