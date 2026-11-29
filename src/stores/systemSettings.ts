import { ref, watch } from "vue";
import { defineStore } from "pinia";
import { useAuthStore } from "./auth";

export const useSystemSettingsStore = defineStore("systemSettings", () => {
  const authStore = useAuthStore();
  
  const brightness = ref(100);
  const isDark = ref(false);
  const desktopIconSize = ref<'small' | 'medium' | 'large'>('medium');
  const desktopSortBy = ref<'default' | 'name'>('default');

  // Load settings for the current user
  function loadUserSettings() {
    const loginId = authStore.user?.login_id || "guest";
    const key = `cims-settings-${loginId}`;
    const saved = localStorage.getItem(key);
    if (saved) {
      try {
        const parsed = JSON.parse(saved);
        if (parsed.brightness !== undefined) brightness.value = parsed.brightness;
        if (parsed.isDark !== undefined) isDark.value = parsed.isDark;
        if (parsed.desktopIconSize !== undefined) desktopIconSize.value = parsed.desktopIconSize;
        if (parsed.desktopSortBy !== undefined) desktopSortBy.value = parsed.desktopSortBy;
      } catch (e) {
        console.error("Failed to parse user settings:", e);
      }
    } else {
      // Reset to defaults for guest or if no settings saved
      brightness.value = 100;
      isDark.value = false;
      desktopIconSize.value = 'medium';
      desktopSortBy.value = 'default';
    }
  }

  // Save settings for the current user
  function saveUserSettings() {
    const loginId = authStore.user?.login_id || "guest";
    const key = `cims-settings-${loginId}`;
    const data = {
      brightness: brightness.value,
      isDark: isDark.value,
      desktopIconSize: desktopIconSize.value,
      desktopSortBy: desktopSortBy.value,
    };
    localStorage.setItem(key, JSON.stringify(data));
  }

  // Watch for changes to save them automatically
  watch([brightness, isDark, desktopIconSize, desktopSortBy], () => {
    saveUserSettings();
  }, { deep: true });

  // Watch for user login/logout to load correct settings
  watch(() => authStore.user?.login_id, () => {
    loadUserSettings();
  });

  // Initial load
  loadUserSettings();

  return { brightness, isDark, desktopIconSize, desktopSortBy, loadUserSettings, saveUserSettings };
});
