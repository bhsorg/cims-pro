import { ref, onMounted, onUnmounted } from "vue";

export function useClock(use12Hour = true) {
  const currentTime = ref("");
  const currentDate = ref("");
  let clockInterval: any = null;

  function updateClock() {
    const now = new Date();
    currentTime.value = now.toLocaleTimeString([], {
      hour: "2-digit",
      minute: "2-digit",
      hour12: use12Hour,
    });

    // Date format dd-mm-yyyy only per agent rules
    const day = String(now.getDate()).padStart(2, "0");
    const month = String(now.getMonth() + 1).padStart(2, "0");
    const year = now.getFullYear();
    currentDate.value = `${day}-${month}-${year}`;
  }

  onMounted(() => {
    updateClock();
    clockInterval = setInterval(updateClock, 1000);
  });

  onUnmounted(() => {
    if (clockInterval) {
      clearInterval(clockInterval);
    }
  });

  return { currentTime, currentDate };
}
