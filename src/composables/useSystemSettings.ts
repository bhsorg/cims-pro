import { watch } from "vue";
import { useTheme } from "vuetify";
import { useSystemSettingsStore } from "../stores/systemSettings";
import { storeToRefs } from "pinia";

export function useSystemSettings() {
  const theme = useTheme();
  const settingsStore = useSystemSettingsStore();
  const { brightness, isDark, desktopIconSize, desktopSortBy } = storeToRefs(settingsStore);

  // Sync brightness ref to HTML element styling filter
  watch(
    brightness,
    (newVal) => {
      document.documentElement.style.filter = `brightness(${newVal}%)`;
    },
    { immediate: true }
  );

  // Sync isDark ref to Vuetify's theme
  watch(
    isDark,
    (newVal) => {
      const mode = newVal ? "dark" : "light";
      if (typeof (theme as any).change === 'function') {
        (theme as any).change(mode);
      } else {
        theme.global.name.value = mode;
      }
    },
    { immediate: true }
  );

  function setDarkTheme(isNight: boolean) {
    isDark.value = isNight;
  }

  return { brightness, isDark, desktopIconSize, desktopSortBy, setDarkTheme };
}
