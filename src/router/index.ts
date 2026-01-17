import { createRouter, createWebHistory } from "vue-router";
import type { RouteRecordRaw } from "vue-router";

export const SETTINGS_PAGE = "settings";
export const SERVICES_PAGE = "services";
export const REQUESTS_PAGE = "requests";
export const HOME_PAGE = "home";

const routes: RouteRecordRaw[] = [
  {
    path: `/${HOME_PAGE}`,
    name: HOME_PAGE,
    component: () => import("@/pages/DashboardPage.vue"),
  },
  {
    path: `/${SERVICES_PAGE}`,
    name: SERVICES_PAGE,
    component: () => import("@/pages/ServicesHomePage.vue"),
  },
  {
    path: `/${REQUESTS_PAGE}`,
    name: REQUESTS_PAGE,
    component: () => import("@/pages/RequestsHomePage.vue"),
  },
  {
    path: `/${SETTINGS_PAGE}`,
    name: SETTINGS_PAGE,
    component: () => import("@/pages/SettingsPage.vue"),
  },
];

const router = createRouter({
  history: createWebHistory(),
  routes,
});

export default router;

