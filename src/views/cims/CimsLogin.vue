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

// Use clock composable
const { currentTime, currentDate } = useClock();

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
</script>

<template>
  <div class="login-screen" :class="{ 'light-theme': !isDark }">
    <!-- Bottom-left: time & date -->
    <div class="bottom-left-info">
      <div class="time">{{ currentTime }}</div>
      <div class="date">{{ currentDate }}</div>
    </div>

    <!-- Desktop Watermark -->
    <div class="desktop-watermark">
      <div class="watermark-title">CIMS Pro OS</div>
      <div class="watermark-sub">Evaluation Copy</div>
    </div>

    <!-- Bottom-right: network & power -->
    <div class="bottom-right-icons">
      <v-btn icon variant="text" class="sys-icon-btn" aria-label="Network">
        <v-icon size="20">mdi-signal</v-icon>
      </v-btn>
      <v-btn icon variant="text" class="sys-icon-btn" aria-label="Accessibility">
        <v-icon size="20">mdi-human</v-icon>
      </v-btn>
      <v-btn icon variant="text" class="sys-icon-btn" aria-label="Database Settings" title="Database Settings"
        @click="handleOpenSetup">
        <v-icon size="20">mdi-cog</v-icon>
      </v-btn>
      <v-btn icon variant="text" class="sys-icon-btn" aria-label="Power" @click="handlePower">
        <v-icon size="20">mdi-power</v-icon>
      </v-btn>
    </div>

    <ExitPasswordDialog v-model="showExitDialog" :mode="authDialogMode"
      @verified-setup="setupStore.isConfigured = false" />

    <!-- Centered login panel -->
    <div class="login-panel">
      <div class="login-content">
        <!-- Brand logo -->
        <div class="brand-mark mb-6">
          <svg viewBox="0 0 48 48" width="40" height="40">
            <polygon points="24,2 44,13 44,35 24,46 4,35 4,13" fill="none" stroke="url(#cimsGrad)" stroke-width="2.5" />
            <circle cx="24" cy="24" r="6" fill="url(#cimsGrad)" />
            <defs>
              <linearGradient id="cimsGrad" x1="0" y1="0" x2="1" y2="1">
                <stop offset="0%" stop-color="#06E5F0" />
                <stop offset="100%" stop-color="#9B5CFF" />
              </linearGradient>
            </defs>
          </svg>
          <span class="brand-name font-weight-bold">CIMS Pro OS</span>
        </div>

        <!-- Step 1: Roll No. Input -->
        <v-card v-if="loginStep === 'id'" width="320px" color="transparent" flat class="pa-2 d-flex flex-column gap-3">
          <v-text-field v-model="loginId" placeholder="Roll No." variant="solo" density="compact"
            name="cims-roll-no" autocomplete="off" autocapitalize="off" spellcheck="false"
            class="custom-input" prepend-inner-icon="mdi-account" hide-details="auto" autofocus :disabled="lookingUp"
            @keydown.enter="handleLookup" />

          <div v-if="loginError" class="text-caption text-error text-left pl-2">
            {{ loginError }}
          </div>

          <v-btn block class="signin-btn-flat mt-2" height="40" :loading="lookingUp" prepend-icon="mdi-arrow-right"
            @click="handleLookup">
            Next
          </v-btn>
        </v-card>

        <!-- Step 2: Show student + Password Input -->
        <v-card v-else width="320px" color="transparent" flat class="pa-2 d-flex flex-column align-center gap-3">
          <!-- Student avatar and name -->
          <v-avatar size="80" class="student-avatar-circle mb-2">
            <v-img :src="displayAvatar" alt="User avatar" cover />
          </v-avatar>
          <div class="student-display-name mb-2">{{ studentFullName }}</div>
          <div class="student-code-display mb-4">{{ studentInfo?.student_code }}</div>

          <v-text-field v-model="password" :type="showPassword ? 'text' : 'password'" placeholder="Password"
            name="cims-login-pass" autocomplete="new-password" autocapitalize="off" spellcheck="false"
            variant="solo" density="compact" class="custom-input" style="width: 100%;" prepend-inner-icon="mdi-lock"
            :append-inner-icon="showPassword ? 'mdi-eye-off' : 'mdi-eye'" hide-details="auto" autofocus
            :disabled="loggingIn" @click:append-inner="showPassword = !showPassword" @keydown.enter="handleLogin" />

          <div v-if="loginError" class="text-caption text-error text-left pl-2" style="width: 100%;">
            {{ loginError }}
          </div>

          <v-btn block class="signin-btn-flat mt-2" height="40" :loading="loggingIn" prepend-icon="mdi-login"
            @click="handleLogin">
            Sign In
          </v-btn>

          <v-btn variant="text" size="small" class="back-btn mt-1" prepend-icon="mdi-arrow-left" @click="handleBack">
            Not you? Go back
          </v-btn>
        </v-card>

        <div class="signin-hint mt-4">
          {{ loginStep === 'id' ? 'Enter your Roll No. to continue' : 'Press Enter to sign in' }}
        </div>
      </div>
    </div>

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
.login-screen {
  width: 100vw;
  height: 100vh;
  position: relative;
  overflow: hidden;
  background: radial-gradient(ellipse at top, #131a2e 0%, #060810 70%);
  display: flex;
  align-items: center;
  justify-content: center;
  font-family: 'Segoe UI', 'Inter', Roboto, Arial, sans-serif;
}

/* ---------- Login panel ---------- */
.login-panel {
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 2;
}

.login-content {
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  padding: 32px;
}

.brand-mark {
  display: flex;
  align-items: center;
  gap: 12px;
}

.brand-name {
  color: #ffffff;
  font-size: 1.3rem;
  letter-spacing: 2px;
}

/* Student info display */
.student-avatar-circle {
  border: 2px solid rgba(255, 255, 255, 0.3);
  background-color: rgba(255, 255, 255, 0.05);
}

.student-display-name {
  font-size: 1.4rem;
  font-weight: 300;
  color: #ffffff;
  letter-spacing: 0.5px;
}

.student-code-display {
  font-size: 0.8rem;
  color: rgba(255, 255, 255, 0.5);
  letter-spacing: 1px;
}

.back-btn {
  color: rgba(255, 255, 255, 0.6) !important;
  text-transform: none;
  font-size: 0.75rem;
}

.back-btn:hover {
  color: #ffffff !important;
}

.custom-input :deep(.v-field) {
  border-radius: 8px;
  background: rgba(255, 255, 255, 0.06);
  border: 1px solid rgba(255, 255, 255, 0.12);
}

.custom-input :deep(input) {
  color: #fff;
  caret-color: #ffffff !important;
  user-select: text !important;
  cursor: text !important;
}

.custom-input :deep(.v-icon) {
  color: rgba(255, 255, 255, 0.7);
}

.signin-btn-flat {
  background: linear-gradient(135deg, #06e5f0, #9b5cff) !important;
  color: #06101f !important;
  border-radius: 8px;
  font-weight: bold;
  text-transform: none;
}

.signin-hint {
  color: rgba(255, 255, 255, 0.5);
  font-size: 0.75rem;
}

/* ---------- Bottom-left clock ---------- */
.bottom-left-info {
  position: absolute;
  left: 40px;
  bottom: 32px;
  color: #fff;
  z-index: 2;
}

.bottom-left-info .time {
  font-size: clamp(1.8rem, 3vw, 2.6rem);
  font-weight: 300;
  line-height: 1;
}

.bottom-left-info .date {
  font-size: clamp(0.9rem, 1.2vw, 1.1rem);
  margin-top: 6px;
  color: rgba(255, 255, 255, 0.75);
}

/* ---------- Bottom-right icons ---------- */
.bottom-right-icons {
  position: absolute;
  right: 32px;
  bottom: 24px;
  display: flex;
  gap: 4px;
  z-index: 2;
}

.sys-icon-btn {
  color: #fff !important;
}

.sys-icon-btn:hover {
  background: rgba(255, 255, 255, 0.1) !important;
}

/* ---------- Desktop Watermark ---------- */
.desktop-watermark {
  position: absolute;
  right: 32px;
  bottom: 80px;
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

/* ---------- Responsive breakpoints ---------- */
@media (max-width: 1366px) {
  .login-content {
    padding: 24px;
  }
}

@media (min-width: 2560px) {
  .bottom-left-info .time {
    font-size: 3.4rem;
  }
}

/* ---------- Light theme overrides ---------- */
.login-screen.light-theme {
  background: radial-gradient(ellipse at top, #e2ebf0 0%, #cfd9df 70%);
  color: #1a1a1a;
}

.login-screen.light-theme .brand-name {
  color: #1a1a1a;
}

.login-screen.light-theme .time {
  color: #1a1a1a;
}

.login-screen.light-theme .date {
  color: rgba(0, 0, 0, 0.6);
}

.login-screen.light-theme .sys-icon-btn {
  color: #1a1a1a !important;
}

.login-screen.light-theme .signin-hint {
  color: rgba(0, 0, 0, 0.5);
}

.login-screen.light-theme .custom-input :deep(.v-field) {
  background: rgba(0, 0, 0, 0.05) !important;
  border-color: rgba(0, 0, 0, 0.1) !important;
}

.login-screen.light-theme .custom-input :deep(input) {
  color: #1a1a1a !important;
  caret-color: #1a1a1a !important;
  user-select: text !important;
  cursor: text !important;
}

.login-screen.light-theme .custom-input :deep(.v-icon) {
  color: rgba(0, 0, 0, 0.6) !important;
}

.login-screen.light-theme .student-display-name {
  color: #1a1a1a;
}

.login-screen.light-theme .student-code-display {
  color: rgba(0, 0, 0, 0.5);
}

.login-screen.light-theme .student-avatar-circle {
  border-color: rgba(0, 0, 0, 0.15);
  background-color: rgba(0, 0, 0, 0.04);
}

.login-screen.light-theme .back-btn {
  color: rgba(0, 0, 0, 0.5) !important;
}

.login-screen.light-theme .watermark-title {
  color: #000000;
}

.login-screen.light-theme .watermark-sub {
  color: rgba(0, 0, 0, 0.6);
}
</style>
