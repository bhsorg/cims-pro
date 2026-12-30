import { createApp } from "vue";
import App from "./App.vue";
import { createPinia } from 'pinia'
import piniaPluginPersistedstate from 'pinia-plugin-persistedstate'
import vuetify from "./plugins/vuetify";
import "./assets/app.css";
import { reportRuntimeError } from "./composables/useErrorReporter";

if (import.meta.env.PROD) {
  window.addEventListener(
    "keydown",
    (e: KeyboardEvent) => {
      const key = (e.key || "").toLowerCase();
      const ctrl = e.ctrlKey || e.metaKey;
      const shift = e.shiftKey;
      const alt = e.altKey;

      const block =
        e.key === "F3" ||
        e.key === "F5" ||
        e.key === "F7" ||
        e.key === "F12" ||
        e.key === "PrintScreen" ||
        (alt && (e.key === "ArrowLeft" || e.key === "ArrowRight")) ||
        (ctrl &&
          !shift &&
          (key === "f" ||
            key === "g" ||
            key === "h" ||
            key === "j" ||
            key === "n" ||
            key === "o" ||
            key === "p" ||
            key === "r" ||
            key === "s" ||
            key === "u" ||
            key === "w" ||
            key === "+" ||
            key === "=" ||
            key === "-" ||
            key === "_" ||
            key === "0")) ||
        (ctrl &&
          shift &&
          (key === "i" ||
            key === "j" ||
            key === "c" ||
            key === "r" ||
            key === "p" ||
            key === "f" ||
            key === "g" ||
            key === "s" ||
            key === "n" ||
            key === "u"));

      if (block) {
        e.preventDefault();
        e.stopPropagation();
      }
    },
    { capture: true }
  );

  window.addEventListener("contextmenu", (e: MouseEvent) => {
    if (!e.defaultPrevented) {
      e.preventDefault();
    }
  });
}

const app = createApp(App);

app.config.errorHandler = (err, _instance, info) => {
  console.error("[Vue error]", info, err);
  reportRuntimeError(err, `vue:${info}`, "error");
};

window.addEventListener("error", (event) => {
  reportRuntimeError(event.error || event.message, "window:error", "error");
});

window.addEventListener("unhandledrejection", (event) => {
  reportRuntimeError(event.reason, "window:unhandledrejection", "error");
});

const pinia = createPinia()
pinia.use(piniaPluginPersistedstate)

app.use(pinia);
app.use(vuetify);

app.mount("#app");
