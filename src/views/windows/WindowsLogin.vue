<script setup lang="ts">
import { ref, computed } from "vue";
import { useAuthStore } from "../../stores/auth";
import { useSetupStore } from "../../stores/setup";
import ExitPasswordDialog from "../../components/ExitPasswordDialog.vue";
import FeeAlertDialog from "../../components/FeeAlertDialog.vue";
import SessionCompleteDialog from "../../components/SessionCompleteDialog.vue";
import { useClock } from "../../composables/useClock";
import { useSystemSettings } from "../../composables/useSystemSettings";
import { invoke } from "@tauri-apps/api/core";

import maleAvatar from "../../assets/male.png";
import femaleAvatar from "../../assets/female.png";
import teacherMaleAvatar from "../../assets/teacher_male.png";
import teacherFemaleAvatar from "../../assets/teacher_female.png";

const authStore = useAuthStore();
const setupStore = useSetupStore();

const { isDark } = useSystemSettings();

// Step state: 'id' = enter login ID, 'password' = enter password
const loginStep = ref<"id" | "password">("id");

// Form states
const loginId = ref("");
const password = ref("");
const showPassword = ref(false);
const loggingIn = ref(false);
const lookingUp = ref(false);
const loginError = ref("");

// Looked-up student info
const studentInfo = ref<{
  id: number;
  student_code: string;
  first_name: string;
  middle_name: string | null;
  last_name: string;
  avatar: string | null;
  gender?: string;
  login_id: string;
  role_id?: number;
  next_due_date: string | null;
  regular_fee: number | null;
  payment_schedule: string | null;
  bussiness_name?: string | null;
} | null>(null);

const feeAlertDialog = ref(false);
const sessionCompleteDialog = ref(false);
const sessionCompleteBusiness = ref("");

function showSessionError(err: unknown) {
  const msg = String(err);
  if (msg.startsWith("PRACTICAL_SESSION_COMPLETED|")) {
    const parts = msg.split("|");
    sessionCompleteBusiness.value = parts[2] || "";
    sessionCompleteDialog.value = true;
    loginStep.value = "id";
    password.value = "";
    studentInfo.value = null;
  } else if (msg.startsWith("PRACTICAL_NOT_STARTED|")) {
    const parts = msg.split("|");
    const startTime = parts[1] || "scheduled time";
    const nowTime = parts[2] ? ` (Current time: ${parts[2]})` : "";
    loginError.value = `Your practical time starts at ${startTime}. You cannot login before your scheduled time.${nowTime}`;
    loginStep.value = "id";
    password.value = "";
    studentInfo.value = null;
  } else if (msg.startsWith("PRACTICAL_WINDOW_ENDED|")) {
    const parts = msg.split("|");
    const startTime = parts[1] || "";
    const endTime = parts[2] || "";
    const nowTime = parts[3] ? ` (Current time: ${parts[3]})` : "";
    loginError.value = `Your practical time window (${startTime} - ${endTime}) has ended.${nowTime}`;
    loginStep.value = "id";
    password.value = "";
    studentInfo.value = null;
  } else {
    loginError.value = msg;
  }
}

const displayAvatar = computed(() => {
  if (studentInfo.value?.avatar) {
    return studentInfo.value.avatar;
  }
  const isTeacher = studentInfo.value?.role_id === 2;
  const gender = (studentInfo.value?.gender || "Male").toLowerCase();
  if (isTeacher) {
    return gender === "female" ? teacherFemaleAvatar : teacherMaleAvatar;
  } else {
    return gender === "female" ? femaleAvatar : maleAvatar;
  }
});

// Use clock with 24-hour format for Windows lock screen
const { currentTime, currentDate } = useClock(false);

const dbPath = computed(() => {
  if (setupStore.dbType === "sqlite") {
    return setupStore.sqlitePath;
  } else {
    return `mysql://${setupStore.mysqlUser}:${setupStore.mysqlPass}@${setupStore.mysqlHost}:${setupStore.mysqlPort}/${setupStore.mysqlDb}`;
  }
});

const studentFullName = computed(() => {
  if (!studentInfo.value) return "";
  const { first_name, middle_name, last_name } = studentInfo.value;
  return [first_name, middle_name, last_name].filter(Boolean).join(" ");
});

function parseMonthName(mStr: string): number {
  const months: Record<string, number> = {
    jan: 0, january: 0,
    feb: 1, february: 1,
    mar: 2, march: 2,
    apr: 3, april: 3,
    may: 4,
    jun: 5, june: 5,
    jul: 6, july: 6,
    aug: 7, august: 7,
    sep: 8, september: 8, sept: 8,
    oct: 9, october: 9,
    nov: 10, november: 10,
    dec: 11, december: 11
  };
  const key = mStr.toLowerCase().trim();
  if (key in months) {
    return months[key];
  }
  const parsed = parseInt(mStr);
  return isNaN(parsed) ? -1 : parsed - 1;
}

function formatDateForView(dateStr: string | null | undefined): string {
  if (!dateStr) return "—";
  const cleanStr = dateStr.split("T")[0].split(" ")[0].trim();
  const parts = cleanStr.split(/[-/]/);
  if (parts.length === 3) {
    if (parts[0].length === 4) {
      // YYYY-MM-DD
      const year = parts[0];
      const monthStr = parts[1];
      const day = parts[2];
      const monthNum = parseMonthName(monthStr) + 1;
      const monthFormatted = monthNum < 10 ? `0${monthNum}` : `${monthNum}`;
      return `${day}-${monthFormatted}-${year}`;
    } else if (parts[2].length === 4) {
      // DD-MM-YYYY
      const day = parts[0];
      const monthStr = parts[1];
      const year = parts[2];
      const monthNum = parseMonthName(monthStr) + 1;
      const monthFormatted = monthNum < 10 ? `0${monthNum}` : `${monthNum}`;
      return `${day}-${monthFormatted}-${year}`;
    }
  }
  return dateStr;
}

function getDaysDiff(dueDateStr: string): number {
  if (!dueDateStr) return 9999;
  const cleanStr = dueDateStr.split("T")[0].split(" ")[0].trim();
  let dueDate: Date | null = null;
  const parts = cleanStr.split(/[-/]/);
  if (parts.length === 3) {
    if (parts[0].length === 4) {
      // YYYY-MM-DD
      const year = parseInt(parts[0]);
      const month = parseMonthName(parts[1]);
      const day = parseInt(parts[2]);
      if (month !== -1 && !isNaN(year) && !isNaN(day)) {
        dueDate = new Date(year, month, day);
      }
    } else if (parts[2].length === 4) {
      // DD-MM-YYYY
      const year = parseInt(parts[2]);
      const month = parseMonthName(parts[1]);
      const day = parseInt(parts[0]);
      if (month !== -1 && !isNaN(year) && !isNaN(day)) {
        dueDate = new Date(year, month, day);
      }
    }
  }

  if (!dueDate || isNaN(dueDate.getTime())) {
    dueDate = new Date(dueDateStr);
  }

  if (!dueDate || isNaN(dueDate.getTime())) return 9999;

  const today = new Date();
  today.setHours(0, 0, 0, 0);
  dueDate.setHours(0, 0, 0, 0);

  const diffTime = dueDate.getTime() - today.getTime();
  return Math.ceil(diffTime / (1000 * 60 * 60 * 24));
}

async function handleLookup() {
  if (!loginId.value.trim()) {
    loginError.value = "Please enter your Roll No.";
    return;
  }
  loginError.value = "";
  lookingUp.value = true;

  try {
    const result = await invoke("lookup_student", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      loginId: loginId.value.trim(),
    }) as any;
    studentInfo.value = result;

    if (result.role_id === 4) {
      if (result.next_due_date) {
        const diff = getDaysDiff(result.next_due_date);
        if (diff < 0) {
          loginError.value = "Your account has been suspended due to unpaid fees. Please contact administration.";
          studentInfo.value = null;
          return;
        } else if (diff <= 7) {
          feeAlertDialog.value = true;
          return;
        }
      }
    }

    loginStep.value = "password";
  } catch (err) {
    console.error("Lookup failed:", err);
    showSessionError(err);
  } finally {
    lookingUp.value = false;
  }
}

function proceedToPassword() {
  feeAlertDialog.value = false;
  loginStep.value = "password";
}

function handleBack() {
  loginStep.value = "id";
  password.value = "";
  loginError.value = "";
  studentInfo.value = null;
  feeAlertDialog.value = false;
}

async function handleLogin() {
  if (!password.value) {
    loginError.value = "Please enter your password";
    return;
  }
  loginError.value = "";
  loggingIn.value = true;

  try {
    const student = await invoke("student_login", {
      dbType: setupStore.dbType,
      dbPath: dbPath.value,
      loginId: loginId.value.trim(),
      passwordPlain: password.value,
    });
    authStore.loginSuccess(student);
  } catch (err) {
    console.error("Login failed:", err);
    showSessionError(err);
  } finally {
    loggingIn.value = false;
  }
}

const showExitDialog = ref(false);
const authDialogMode = ref<"exit" | "setup">("exit");

function handleOpenSetup() {
  authDialogMode.value = "setup";
  showExitDialog.value = true;
}

function handlePower() {
  authDialogMode.value = "exit";
  showExitDialog.value = true;
}

function handleNetwork() {
  console.log("Network status clicked");
}

function handleAccessibility() {
  console.log("Accessibility clicked");
}
</script>

<template>
  <div class="windows-login-container" :class="{ 'light-theme': !isDark }">
    <!-- Bottom-left Clock and Date -->
    <div class="clock-section">
      <div class="time-display">{{ currentTime }}</div>
      <div class="date-display">{{ currentDate }}</div>
    </div>

    <!-- Centered Login Box -->
    <div class="login-box">
      <!-- Step 1: Login ID entry (show generic avatar) -->
      <template v-if="loginStep === 'id'">
        <v-avatar size="120" class="user-avatar-circle mb-4">
          <v-icon size="64" color="rgba(255,255,255,0.7)">mdi-account-circle</v-icon>
        </v-avatar>

        <div class="username-display mb-6">Sign in</div>

        <div class="login-id-form-row">
          <v-text-field v-model="loginId" placeholder="Roll No." variant="solo" density="comfortable"
            name="win-roll-no" autocomplete="off" autocapitalize="off" spellcheck="false"
            hide-details autofocus single-line class="login-id-text-field" bg-color="#2a2a2a" color="#ffffff"
            prepend-inner-icon="mdi-account" :disabled="lookingUp" @keydown.enter="handleLookup" />
          <v-btn icon class="login-action-btn" :loading="lookingUp" aria-label="Next" color="#0078d7" variant="flat"
            @click="handleLookup">
            <v-icon icon="mdi-arrow-right" />
          </v-btn>
        </div>

        <div v-if="loginError" class="text-caption text-error text-left w-100 mt-2 pl-1"
          style="color: #ff5252 !important; text-align: left; width: 100%;">
          {{ loginError }}
        </div>

        <div class="signin-hint-text mt-3" v-if="!loginError">Enter your Roll No. to continue</div>
      </template>

      <!-- Step 2: Show student avatar + name, password entry -->
      <template v-else>
        <v-avatar size="120" class="user-avatar-circle mb-4">
          <v-img :src="displayAvatar" alt="User avatar" cover />
        </v-avatar>

        <div class="username-display mb-1">{{ studentFullName }}</div>
        <div class="student-code-label mb-6">{{ studentInfo?.student_code }}</div>

        <div class="password-form-row">
          <v-text-field v-model="password" :type="showPassword ? 'text' : 'password'" placeholder="Password"
            name="win-login-pass" autocomplete="new-password" autocapitalize="off" spellcheck="false"
            variant="solo" density="comfortable" hide-details autofocus single-line class="password-text-field"
            bg-color="#2a2a2a" color="#ffffff" :append-inner-icon="showPassword ? 'mdi-eye-off' : 'mdi-eye'"
            :disabled="loggingIn" @click:append-inner="showPassword = !showPassword" @keydown.enter="handleLogin" />
          <v-btn icon class="login-action-btn" :loading="loggingIn" aria-label="Sign in" color="#0078d7" variant="flat"
            @click="handleLogin">
            <v-icon icon="mdi-arrow-right" />
          </v-btn>
        </div>

        <div v-if="loginError" class="text-caption text-error text-left w-100 mt-2 pl-1"
          style="color: #ff5252 !important; text-align: left; width: 100%;">
          {{ loginError }}
        </div>

        <div class="signin-hint-text mt-3" v-if="!loginError">Press Enter to sign in</div>

        <v-btn variant="text" size="small" class="back-link-btn mt-3" prepend-icon="mdi-arrow-left" @click="handleBack">
          Not you? Go back
        </v-btn>
      </template>
    </div>

    <!-- Bottom-right System Actions -->
    <div class="system-actions-section">
      <v-btn icon variant="plain" class="action-icon-btn" aria-label="Network" color="#ffffff" @click="handleNetwork">
        <v-icon icon="mdi-wifi" />
      </v-btn>
      <v-btn icon variant="plain" class="action-icon-btn" aria-label="Accessibility" color="#ffffff"
        @click="handleAccessibility">
        <v-icon icon="mdi-human" />
      </v-btn>
      <v-btn icon variant="plain" class="action-icon-btn" aria-label="Database Settings" title="Database Settings"
        color="#ffffff" @click="handleOpenSetup">
        <v-icon icon="mdi-cog" />
      </v-btn>
      <v-btn icon variant="plain" class="action-icon-btn" aria-label="Power" color="#ffffff" @click="handlePower">
        <v-icon icon="mdi-power" />
      </v-btn>
    </div>

    <ExitPasswordDialog v-model="showExitDialog" :mode="authDialogMode"
      @verified-setup="setupStore.isConfigured = false" />

    <!-- Bilingual Fee Alert Dialog -->
    <FeeAlertDialog
      :model-value="feeAlertDialog"
      :student-name="studentFullName"
      :payment-schedule="studentInfo?.payment_schedule"
      :regular-fee="studentInfo?.regular_fee"
      :due-date-formatted="formatDateForView(studentInfo?.next_due_date)"
      :business-name="studentInfo?.bussiness_name"
      @cancel="handleBack"
      @proceed="proceedToPassword"
    />

    <!-- Practical Session Completed Dialog -->
    <SessionCompleteDialog
      :model-value="sessionCompleteDialog"
      :business-name="sessionCompleteBusiness"
      @close="sessionCompleteDialog = false"
    />
  </div>
</template>

<style scoped>
.windows-login-container {
  width: 100vw;
  height: 100vh;
  position: relative;
  background-color: #004b87;
  display: flex;
  align-items: center;
  justify-content: center;
  font-family: "Segoe UI", -apple-system, BlinkMacSystemFont, Roboto, sans-serif;
  color: #ffffff;
  user-select: none;
  overflow: hidden;
}

/* Clock & Date (Bottom-Left) */
.clock-section {
  position: absolute;
  left: 48px;
  bottom: 48px;
  text-align: left;
}

.time-display {
  font-size: 80px;
  font-weight: 300;
  line-height: 1;
}

.date-display {
  font-size: 24px;
  font-weight: 400;
  margin-top: 8px;
  color: #e0e0e0;
}

/* Login Center Panel */
.login-box {
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  width: 320px;
}

.user-avatar-circle {
  border: 2px solid #ffffff;
  background-color: #1f1f1f;
}

.username-display {
  font-size: 32px;
  font-weight: 300;
  letter-spacing: 0.5px;
}

.student-code-label {
  font-size: 13px;
  color: rgba(255, 255, 255, 0.55);
  letter-spacing: 1px;
}

.login-id-form-row,
.password-form-row {
  display: flex;
  width: 100%;
  align-items: center;
  gap: 4px;
}

.login-id-text-field,
.password-text-field {
  flex-grow: 1;
}

.login-id-text-field :deep(.v-field),
.password-text-field :deep(.v-field) {
  border-radius: 0px !important;
  border: 1px solid rgba(255, 255, 255, 0.4) !important;
}

.login-id-text-field :deep(.v-field:hover),
.password-text-field :deep(.v-field:hover) {
  border-color: rgba(255, 255, 255, 0.8) !important;
}

.login-id-text-field :deep(.v-field--focused),
.password-text-field :deep(.v-field--focused) {
  border: 2px solid #38bdf8 !important;
  outline: 2px solid rgba(56, 189, 248, 0.45) !important;
  outline-offset: 0px;
  box-shadow: none !important;
}

.login-id-text-field :deep(input),
.password-text-field :deep(input) {
  color: #ffffff !important;
  caret-color: #ffffff !important;
  user-select: text !important;
  cursor: text !important;
  font-size: 15px;
}

.login-id-text-field :deep(.v-icon) {
  color: rgba(255, 255, 255, 0.6) !important;
}

.login-action-btn {
  height: 40px !important;
  width: 40px !important;
  border-radius: 0px !important;
  border: 1px solid rgba(255, 255, 255, 0.4) !important;
}

.login-action-btn:hover {
  border-color: #ffffff !important;
  background-color: #1a85e0 !important;
}

.login-action-btn:focus-visible,
.back-link-btn:focus-visible,
.action-icon-btn:focus-visible {
  outline: 2px solid #38bdf8 !important;
  outline-offset: 2px;
}

.signin-hint-text {
  font-size: 13px;
  color: rgba(255, 255, 255, 0.6);
}

.back-link-btn {
  color: rgba(255, 255, 255, 0.6) !important;
  text-transform: none;
  font-size: 12px;
}

.back-link-btn:hover {
  color: #ffffff !important;
}

/* System Actions (Bottom-Right) */
.system-actions-section {
  position: absolute;
  right: 36px;
  bottom: 36px;
  display: flex;
  gap: 16px;
}

.action-icon-btn {
  opacity: 0.85;
}

.action-icon-btn:hover {
  opacity: 1;
  background-color: rgba(255, 255, 255, 0.1);
}

/* ---------- Light theme overrides ---------- */
.windows-login-container.light-theme {
  background-color: #e2ebf0;
  color: #1a1a1a;
}

.windows-login-container.light-theme .time-display {
  color: #1a1a1a;
}

.windows-login-container.light-theme .date-display {
  color: rgba(0, 0, 0, 0.6);
}

.windows-login-container.light-theme .username-display {
  color: #1a1a1a;
}

.windows-login-container.light-theme .student-code-label {
  color: rgba(0, 0, 0, 0.5);
}

.windows-login-container.light-theme .user-avatar-circle {
  border-color: rgba(0, 0, 0, 0.2);
  background-color: #d0d0d0;
}

.windows-login-container.light-theme .login-id-text-field :deep(.v-field),
.windows-login-container.light-theme .password-text-field :deep(.v-field) {
  border-color: rgba(0, 0, 0, 0.2) !important;
  background-color: #ffffff !important;
}

.windows-login-container.light-theme .login-id-text-field :deep(input),
.windows-login-container.light-theme .password-text-field :deep(input) {
  color: #1a1a1a !important;
}

.windows-login-container.light-theme .login-id-text-field :deep(.v-icon),
.windows-login-container.light-theme .password-text-field :deep(.v-icon) {
  color: rgba(0, 0, 0, 0.6) !important;
}

.windows-login-container.light-theme .login-action-btn {
  border-color: rgba(0, 0, 0, 0.2) !important;
}

.windows-login-container.light-theme .signin-hint-text {
  color: rgba(0, 0, 0, 0.6);
}

.windows-login-container.light-theme .back-link-btn {
  color: rgba(0, 0, 0, 0.5) !important;
}

.windows-login-container.light-theme .action-icon-btn {
  color: #1a1a1a !important;
}
</style>
