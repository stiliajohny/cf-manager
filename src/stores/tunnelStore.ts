/**
 * Tunnel store using Zustand
 */
import { create } from "zustand";
import type { TunnelInfo, CreateTunnelRequest } from "../lib/types";
import * as api from "../lib/api";
import { useAuthStore } from "./authStore";

interface TunnelState {
  tunnels: TunnelInfo[];
  selectedTunnel: TunnelInfo | null;
  selectedTunnels: Set<string>; // For multi-select
  loading: boolean;
  error: string | null;

  // Actions
  fetchTunnels: () => Promise<void>;
  createTunnel: (request: CreateTunnelRequest) => Promise<TunnelInfo>;
  startTunnel: (tunnelId: string) => Promise<void>;
  stopTunnel: (tunnelId: string) => Promise<void>;
  deleteTunnel: (tunnelId: string) => Promise<void>;
  refreshTunnel: () => Promise<void>;
  setSelectedTunnel: (tunnel: TunnelInfo | null) => void;
  toggleTunnelSelection: (tunnelId: string) => void;
  clearSelection: () => void;
  setError: (error: string | null) => void;
}

export const useTunnelStore = create<TunnelState>((set, get) => ({
  tunnels: [],
  selectedTunnel: null,
  selectedTunnels: new Set(),
  loading: false,
  error: null,

  fetchTunnels: async () => {
    const authStore = useAuthStore.getState();
    const { credentials, selectedAccount } = authStore;

    if (!credentials) {
      set({ 
        error: "Unable to fetch tunnels: Not authenticated. Please log in again.",
        loading: false 
      });
      return;
    }

    if (!selectedAccount) {
      set({ 
        error: "Unable to fetch tunnels: No account selected. Please select an account from the dropdown.",
        loading: false 
      });
      return;
    }

    set({ loading: true, error: null });
    try {
      console.log("[tunnelStore] Fetching tunnels for account:", selectedAccount.id);
      const tunnels = await api.getTunnels(credentials, selectedAccount.id);
      console.log("[tunnelStore] Received", tunnels.length, "tunnels from API");
      console.log("[tunnelStore] Tunnel details:", tunnels.map(t => ({
        id: t.id,
        name: t.name,
        status: t.status,
        is_running: t.is_running,
        domain: t.domain,
        local_host: t.local_host,
        local_port: t.local_port
      })));
      set({ tunnels, loading: false });
    } catch (error) {
      let errorMessage = "Failed to fetch tunnels from Cloudflare API.";
      
      if (error instanceof Error) {
        errorMessage = `Failed to fetch tunnels: ${error.message}`;
        
        // Add helpful context based on error message
        if (error.message.includes("timeout") || error.message.includes("connection")) {
          errorMessage += "\n\nPossible causes:\n• Check your internet connection\n• Cloudflare API may be temporarily unavailable\n• Firewall or network restrictions may be blocking the request";
        } else if (error.message.includes("401") || error.message.includes("403") || error.message.includes("Authentication")) {
          errorMessage += "\n\nPossible causes:\n• Your credentials may have expired\n• The API token or key may not have the required permissions\n• Try logging out and logging back in";
        } else if (error.message.includes("404")) {
          errorMessage += `\n\nPossible causes:\n• Account ID "${selectedAccount.id}" may not exist\n• You may not have access to this account`;
        }
      } else if (typeof error === "string") {
        errorMessage = `Failed to fetch tunnels: ${error}`;
      }
      
      console.error("Error fetching tunnels:", error);
      set({
        error: errorMessage,
        loading: false,
      });
    }
  },

  createTunnel: async (request) => {
    const authStore = useAuthStore.getState();
    const { credentials } = authStore;

    if (!credentials) {
      const errorMsg = "Unable to create tunnel: Not authenticated. Please log in to your Cloudflare account.";
      set({ error: errorMsg, loading: false });
      throw new Error(errorMsg);
    }

    set({ loading: true, error: null });
    try {
      const tunnel = await api.createTunnel(credentials, request);
      set((state) => ({
        tunnels: [...state.tunnels, tunnel],
        loading: false,
        error: null,
      }));
      return tunnel;
    } catch (error) {
      let errorMessage = "Failed to create tunnel.";
      
      if (error instanceof Error) {
        errorMessage = error.message;
        
        // Enhance error message with additional context if needed
        if (!errorMessage.includes("•") && !errorMessage.includes("Error details:")) {
          // If the error doesn't already have detailed formatting, add some context
          if (errorMessage.includes("timeout") || errorMessage.includes("connection")) {
            errorMessage += "\n\nPossible causes:\n• Check your internet connection\n• Cloudflare API may be temporarily unavailable\n• Firewall or network restrictions may be blocking the request";
          } else if (errorMessage.includes("401") || errorMessage.includes("403") || errorMessage.includes("Authentication")) {
            errorMessage += "\n\nPossible causes:\n• Your credentials may have expired\n• The API token or key may not have the required permissions\n• Try logging out and logging back in";
          } else if (errorMessage.includes("404")) {
            errorMessage += `\n\nPossible causes:\n• Account ID "${request.account_id}" may not exist\n• You may not have access to this account`;
          } else if (errorMessage.includes("409") || errorMessage.includes("already exists")) {
            errorMessage += `\n\nPossible causes:\n• A tunnel with the name "${request.name}" already exists\n• Try using a different name for your tunnel`;
          }
        }
      } else if (typeof error === "string") {
        errorMessage = error;
      }
      
      console.error("Error creating tunnel:", error);
      set({
        error: errorMessage,
        loading: false,
      });
      throw error;
    }
  },

  startTunnel: async (tunnelId: string) => {
    set({ loading: true, error: null });
    try {
      await api.startTunnel(tunnelId);
      set((state) => ({
        tunnels: state.tunnels.map((t) =>
          t.id === tunnelId ? { ...t, is_running: true } : t
        ),
        loading: false,
      }));
    } catch (error) {
      set({
        error: error instanceof Error ? error.message : "Failed to start tunnel",
        loading: false,
      });
      throw error;
    }
  },

  stopTunnel: async (tunnelId: string) => {
    set({ loading: true, error: null });
    try {
      await api.stopTunnel(tunnelId);
      set((state) => ({
        tunnels: state.tunnels.map((t) =>
          t.id === tunnelId ? { ...t, is_running: false } : t
        ),
        loading: false,
      }));
    } catch (error) {
      set({
        error: error instanceof Error ? error.message : "Failed to stop tunnel",
        loading: false,
      });
      throw error;
    }
  },

  deleteTunnel: async (tunnelId: string) => {
    const authStore = useAuthStore.getState();
    const { credentials, selectedAccount } = authStore;

    if (!credentials) {
      const errorMsg = "Unable to delete tunnel: Not authenticated. Please log in again.";
      set({ error: errorMsg, loading: false });
      throw new Error(errorMsg);
    }

    if (!selectedAccount) {
      const errorMsg = "Unable to delete tunnel: No account selected. Please select an account from the dropdown.";
      set({ error: errorMsg, loading: false });
      throw new Error(errorMsg);
    }

    set({ loading: true, error: null });
    try {
      await api.deleteTunnel(credentials, selectedAccount.id, tunnelId);
      set((state) => ({
        tunnels: state.tunnels.filter((t) => t.id !== tunnelId),
        selectedTunnel: state.selectedTunnel?.id === tunnelId ? null : state.selectedTunnel,
        selectedTunnels: new Set([...state.selectedTunnels].filter((id) => id !== tunnelId)),
        loading: false,
      }));
    } catch (error) {
      let errorMessage = "Failed to delete tunnel from Cloudflare API.";
      
      if (error instanceof Error) {
        errorMessage = `Failed to delete tunnel: ${error.message}`;
        
        // Add helpful context based on error message
        if (error.message.includes("timeout") || error.message.includes("connection")) {
          errorMessage += "\n\nPossible causes:\n• Check your internet connection\n• Cloudflare API may be temporarily unavailable";
        } else if (error.message.includes("401") || error.message.includes("403") || error.message.includes("Authentication")) {
          errorMessage += "\n\nPossible causes:\n• Your credentials may have expired\n• The API token or key may not have the required permissions\n• Try logging out and logging back in";
        } else if (error.message.includes("404")) {
          errorMessage += "\n\nPossible causes:\n• The tunnel may have already been deleted\n• The tunnel ID may be invalid";
        }
      } else if (typeof error === "string") {
        errorMessage = `Failed to delete tunnel: ${error}`;
      }
      
      console.error("Error deleting tunnel:", error);
      set({
        error: errorMessage,
        loading: false,
      });
      throw error;
    }
  },

  refreshTunnel: async () => {
    await get().fetchTunnels();
  },

  setSelectedTunnel: (tunnel) => set({ selectedTunnel: tunnel }),

  toggleTunnelSelection: (tunnelId: string) => {
    set((state) => {
      const newSelection = new Set(state.selectedTunnels);
      if (newSelection.has(tunnelId)) {
        newSelection.delete(tunnelId);
      } else {
        newSelection.add(tunnelId);
      }
      return { selectedTunnels: newSelection };
    });
  },

  clearSelection: () => set({ selectedTunnels: new Set() }),

  setError: (error) => set({ error }),
}));

