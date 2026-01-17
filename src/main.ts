import { createApp } from "vue";
import { createPinia } from "pinia";
import App from "./App.vue";
import router from "./router";
import i18n from "./i18n";
import { useThemeStore } from "./store/theme";
import "./App.css";

const app = createApp(App);
const pinia = createPinia();

app.use(pinia);
app.use(router);
app.use(i18n);

// Initialize theme store early to apply dark mode before app renders
useThemeStore();

app.mount("#app");

