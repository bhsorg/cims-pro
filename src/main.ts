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
      const key = e.key.toLowerCase();
      const ctrl = e.ctrlKey || e.metaKey;
      const shift = e.shiftKey;

      const block =
        e.key === "F12" ||
        e.key === "F5" ||
        e.key === "PrintScreen" ||
        (ctrl && (key === "p" || key === "r" || key === "u")) ||
        (ctrl && shift && (key === "i" || key === "j" || key === "c" || key === "r"));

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
