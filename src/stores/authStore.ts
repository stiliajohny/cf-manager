/**
 * Authentication store using Zustand
 */
import { create } from "zustand";
import { persist } from "zustand/middleware";
import type { Credentials, CloudflareAccount, CloudflareZone } from "../lib/types";
import * as api from "../lib/api";

interface AuthState {
  isAuthenticated: boolean;
  authMethod: "token" | "key" | null;
  credentials: Credentials | null;
  accounts: CloudflareAccount[];
  selectedAccount: CloudflareAccount | null;
  zones: CloudflareZone[];
  loading: boolean;
  error: string | null;

  // Actions
  authenticate: (request: Parameters<typeof api.authenticate>[0]) => Promise<void>;
  loadCredentials: () => Promise<void>;
  loadAccounts: () => Promise<void>;
  loadZones: (accountId: string) => Promise<void>;
  setSelectedAccount: (account: CloudflareAccount | null) => void;
  logout: () => Promise<void>;
  setError: (error: string | null) => void;
}

export const useAuthStore = create<AuthState>()(
  persist(
    (set, get) => ({
      isAuthenticated: false,
      authMethod: null,
      credentials: null,
      accounts: [],
      selectedAccount: null,
      zones: [],
      loading: false,
      error: null,

      authenticate: async (request) => {
        set({ loading: true, error: null });
        try {
          await api.authenticate(request);
          const creds: Credentials = {
            auth_method: request.auth_method,
            token: request.token,
            email: request.email,
            api_key: request.api_key,
          };
          set({
            isAuthenticated: true,
            authMethod: request.auth_method,
            credentials: creds,
            loading: false,
          });
          // Load accounts after authentication
          await get().loadAccounts();
        } catch (error) {
          // Extract error message from various error types
          let errorMessage = "Authentication failed";
          if (error instanceof Error) {
            errorMessage = error.message;
          } else if (typeof error === "string") {
            errorMessage = error;
          } else if (error && typeof error === "object" && "message" in error) {
            errorMessage = String(error.message);
          } else {
            errorMessage = String(error) || "Authentication failed";
          }
          
          console.error("Authentication error:", error);
          set({
            error: errorMessage,
            loading: false,
          });
          throw error;
        }
      },

      loadCredentials: async () => {
        try {
          const creds = await api.loadCredentials();
          if (creds) {
            set({
              credentials: creds,
              authMethod: creds.auth_method,
              isAuthenticated: true,
            });
            // Load accounts if authenticated
            await get().loadAccounts();
          }
        } catch (error) {
          console.error("Failed to load credentials:", error);
        }
      },

      loadAccounts: async () => {
        const { credentials } = get();
        if (!credentials) return;

        set({ loading: true, error: null });
        try {
          const accounts = await api.getAccounts(credentials);
          set({ accounts, loading: false });
          // Auto-select first account if available
          if (accounts.length > 0 && !get().selectedAccount) {
            set({ selectedAccount: accounts[0] });
            await get().loadZones(accounts[0].id);
          }
        } catch (error) {
          set({
            error: error instanceof Error ? error.message : "Failed to load accounts",
            loading: false,
          });
        }
      },

      loadZones: async (accountId: string) => {
        const { credentials } = get();
        if (!credentials) {
          set({
            error: "Unable to load zones: Not authenticated. Please log in again.",
            loading: false,
          });
          return;
        }

        set({ loading: true, error: null });
        try {
          const zones = await api.getZones(credentials, accountId);
          set({ zones, loading: false });
        } catch (error) {
          let errorMessage = "Failed to load zones from Cloudflare API.";
          
          if (error instanceof Error) {
            errorMessage = `Failed to load zones: ${error.message}`;
            
            // Add helpful context based on error message
            if (error.message.includes("timeout") || error.message.includes("connection")) {
              errorMessage += "\n\nPossible causes:\n• Check your internet connection\n• Cloudflare API may be temporarily unavailable\n• Firewall or network restrictions may be blocking the request";
            } else if (error.message.includes("401") || error.message.includes("403") || error.message.includes("Authentication")) {
              errorMessage += "\n\nPossible causes:\n• Your credentials may have expired\n• The API token or key may not have the required permissions\n• Try logging out and logging back in";
            } else if (error.message.includes("404")) {
              errorMessage += `\n\nPossible causes:\n• Account ID "${accountId}" may not exist\n• You may not have access to this account`;
            }
          } else if (typeof error === "string") {
            errorMessage = `Failed to load zones: ${error}`;
          }
          
          console.error("Error loading zones:", error);
          set({
            error: errorMessage,
            loading: false,
          });
        }
      },

      setSelectedAccount: (account) => {
        set({ selectedAccount: account });
        if (account) {
          get().loadZones(account.id);
        }
      },

      logout: async () => {
        // Clear all state but keep keychain credentials for auto-population on next login
        set({
          isAuthenticated: false,
          authMethod: null,
          credentials: null,
          accounts: [],
          selectedAccount: null,
          zones: [],
          error: null,
        });
      },

      setError: (error) => set({ error }),
    }),
    {
      name: "auth-storage",
      partialize: (state) => ({
        credentials: state.credentials,
        authMethod: state.authMethod,
        isAuthenticated: state.isAuthenticated,
        selectedAccount: state.selectedAccount,
      }),
    }
  )
);

