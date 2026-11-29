<script setup lang="ts">
import { ref, onMounted } from "vue";
import { useSystemSettings } from "../../composables/useSystemSettings";

const emit = defineEmits(["finished"]);
const statusText = ref("Initializing system components...");
const progress = ref(10);
const { isDark } = useSystemSettings();

onMounted(() => {
  // Step 1: UI loading (0.8s)
  setTimeout(() => {
    statusText.value = "Connecting to database...";
    progress.value = 45;
  }, 800);

  // Step 2: System configuration scan (1.6s)
  setTimeout(() => {
    statusText.value = "Verifying machine registration...";
    progress.value = 80;
  }, 1600);

  // Step 3: Finished (2.4s)
  setTimeout(() => {
    progress.value = 100;
    statusText.value = "Ready";
    emit("finished");
  }, 2400);
});
</script>

<template>
  <div class="splash-screen" :class="{ 'light-theme': !isDark }">
    <div class="splash-content text-center">
      <h1 class="system-title mb-4">CIMS PRO</h1>
      <div class="status-box">
        <div class="status-msg mb-2">{{ statusText }}</div>
        <v-progress-linear
          :model-value="progress"
          color="cyan"
          height="6"
          rounded
          class="progress-bar"
        />
      </div>
    </div>
  </div>
</template>

<style scoped>
.splash-screen {
  width: 100vw;
  height: 100vh;
  display: flex;
  align-items: center;
  justify-content: center;
  background-color: #060810;
  color: #ffffff;
  font-family: 'Segoe UI', Inter, sans-serif;
  user-select: none;
}

.splash-screen.light-theme {
  background-color: #e2ebf0;
  color: #1a1a1a;
}

.splash-content {
  width: 320px;
}

.system-title {
  font-size: 2.5rem;
  font-weight: 700;
  letter-spacing: 2px;
  text-shadow: 0 0 10px rgba(6, 229, 240, 0.4);
}

.splash-screen.light-theme .system-title {
  text-shadow: none;
  color: #004b87;
}

.status-box {
  width: 100%;
}

.status-msg {
  font-size: 0.85rem;
  opacity: 0.8;
}

.progress-bar {
  background-color: rgba(255, 255, 255, 0.1) !important;
}

.splash-screen.light-theme .progress-bar {
  background-color: rgba(0, 0, 0, 0.1) !important;
}
</style>
