import { defineStore } from "pinia";

export const useNavigationStore = defineStore("navigation", {
  state: (): { currentPage: "main" | "settings" } => ({
    currentPage: "main",
  }),
  
  actions: {
    setCurrentPage(page: "main" | "settings") {
      this.currentPage = page;
    },
  },
});
