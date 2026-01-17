import { defineStore } from "pinia";
import type { Endpoint, Service } from "../types/models";

export type TabType = "endpoint" | "environments" | "history" | "service-settings";

export interface Tab {
  id: string;
  type: TabType;
  serviceId: string;
  endpointId?: string; // For endpoint and history tabs
  label: string;
  serviceName: string;
}

export const useTabsStore = defineStore("tabs", {
  state: (): { tabs: Tab[]; activeTabId: string | null } => ({
    tabs: [],
    activeTabId: null,
  }),
  
  actions: {
    openTab(service: Service, endpoint: Endpoint) {
      const existingTab = this.tabs.find(t => t.type === "endpoint" && t.endpointId === endpoint.id);
      
      if (existingTab) {
        // Tab already open, just activate it
        this.activeTabId = existingTab.id;
      } else {
        // Create new tab
        const newTab: Tab = {
          id: endpoint.id,
          type: "endpoint",
          serviceId: service.id,
          endpointId: endpoint.id,
          label: endpoint.name,
          serviceName: service.name,
        };
        
        this.tabs.push(newTab);
        this.activeTabId = newTab.id;
      }
    },
    
    openEnvironmentsTab(service: Service) {
      const tabId = `environments-${service.id}`;
      const existingTab = this.tabs.find(t => t.type === "environments" && t.serviceId === service.id);
      
      if (existingTab) {
        // Tab already open, just activate it
        this.activeTabId = existingTab.id;
      } else {
        // Create new tab
        const newTab: Tab = {
          id: tabId,
          type: "environments",
          serviceId: service.id,
          label: service.name,
          serviceName: service.name,
        };
        
        this.tabs.push(newTab);
        this.activeTabId = newTab.id;
      }
    },
    
    openHistoryTab(service: Service, endpoint: Endpoint) {
      const tabId = `history-${endpoint.id}`;
      const existingTab = this.tabs.find(t => t.type === "history" && t.endpointId === endpoint.id);
      
      if (existingTab) {
        // Tab already open, just activate it
        this.activeTabId = existingTab.id;
      } else {
        // Create new tab
        const newTab: Tab = {
          id: tabId,
          type: "history",
          serviceId: service.id,
          endpointId: endpoint.id,
          label: `${endpoint.name} | History`,
          serviceName: service.name,
        };
        
        this.tabs.push(newTab);
        this.activeTabId = newTab.id;
      }
    },
    
    openServiceSettingsTab(service: Service) {
      const tabId = `service-settings-${service.id}`;
      const existingTab = this.tabs.find(t => t.type === "service-settings" && t.serviceId === service.id);
      
      if (existingTab) {
        // Tab already open, just activate it
        this.activeTabId = existingTab.id;
      } else {
        // Create new tab
        const newTab: Tab = {
          id: tabId,
          type: "service-settings",
          serviceId: service.id,
          label: `${service.name} | Settings`,
          serviceName: service.name,
        };
        
        this.tabs.push(newTab);
        this.activeTabId = newTab.id;
      }
    },
    
    closeTab(tabId: string) {
      const closedTabIndex = this.tabs.findIndex(t => t.id === tabId);
      this.tabs = this.tabs.filter(t => t.id !== tabId);
      
      // If closing the active tab, activate another one
      if (this.activeTabId === tabId) {
        if (closedTabIndex > 0) {
          // Activate tab to the left
          this.activeTabId = this.tabs[closedTabIndex - 1]?.id ?? null;
        } else if (this.tabs.length > 0) {
          // Activate first tab
          this.activeTabId = this.tabs[0].id;
        } else {
          this.activeTabId = null;
        }
      }
    },
    
    setActiveTab(tabId: string) {
      this.activeTabId = tabId;
    },
    
    closeAllTabs() {
      this.tabs = [];
      this.activeTabId = null;
    },
  },
});
