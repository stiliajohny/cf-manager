/**
 * Tauri API wrapper functions
 */
import { invoke } from "@tauri-apps/api/core";
import type {
  Credentials,
  AuthRequest,
  CloudflareAccount,
  CloudflareZone,
  TunnelInfo,
  TunnelMetrics,
  ZoneMetrics,
  CreateTunnelRequest,
} from "./types";

/**
 * Authenticate with Cloudflare
 */
export async function authenticate(request: AuthRequest): Promise<void> {
  try {
    return await invoke("authenticate", { request });
  } catch (error: any) {
    // Tauri errors can be strings or Error objects
    // Log the raw error for debugging
    console.error("Raw authentication error:", error);
    console.error("Error type:", typeof error);
    console.error("Error constructor:", error?.constructor?.name);
    
    let errorMessage = "Authentication failed";
    
    // Try different ways to extract the error message
    if (typeof error === "string") {
      errorMessage = error;
    } else if (error instanceof Error) {
      errorMessage = error.message || error.toString();
    } else if (error?.message) {
      errorMessage = String(error.message);
    } else if (error?.toString && typeof error.toString === "function") {
      errorMessage = error.toString();
    } else if (error && typeof error === "object") {
      // Try common error properties
      errorMessage = error.error || error.msg || error.err || JSON.stringify(error);
    } else {
      errorMessage = String(error) || "Authentication failed";
    }
    
    // Clean up the error message
    errorMessage = errorMessage.trim();
    if (!errorMessage || errorMessage === "[object Object]") {
      errorMessage = "Authentication failed. Please check your credentials and try again.";
    }
    
    console.error("Extracted error message:", errorMessage);
    throw new Error(errorMessage);
  }
}

/**
 * Load saved credentials
 */
export async function loadCredentials(): Promise<Credentials | null> {
  return invoke("load_credentials_command");
}

/**
 * Save credentials
 */
export async function saveCredentials(creds: Credentials): Promise<void> {
  return invoke("save_credentials_command", { creds });
}

/**
 * Delete credentials from keychain
 */
export async function deleteCredentials(): Promise<void> {
  return invoke("delete_credentials_command");
}

/**
 * Get Cloudflare accounts
 */
export async function getAccounts(creds: Credentials): Promise<CloudflareAccount[]> {
  return invoke("get_accounts", { creds });
}

/**
 * Get zones for an account
 */
export async function getZones(creds: Credentials, accountId: string): Promise<CloudflareZone[]> {
  return invoke("get_zones", { creds, accountId });
}

/**
 * Get tunnels
 */
export async function getTunnels(creds: Credentials, accountId: string): Promise<TunnelInfo[]> {
  return invoke("get_tunnels", { creds, accountId });
}

/**
 * Create a new tunnel
 */
export async function createTunnel(creds: Credentials, request: CreateTunnelRequest): Promise<TunnelInfo> {
  return invoke("create_tunnel", { creds, request });
}

/**
 * Start a tunnel
 */
export async function startTunnel(tunnelId: string): Promise<void> {
  return invoke("start_tunnel_command", { tunnelId });
}

/**
 * Stop a tunnel
 */
export async function stopTunnel(tunnelId: string): Promise<void> {
  return invoke("stop_tunnel_command", { tunnelId });
}

/**
 * Delete a tunnel
 */
export async function deleteTunnel(creds: Credentials, accountId: string, tunnelId: string): Promise<void> {
  return invoke("delete_tunnel_command", { creds, accountId, tunnelId });
}

/**
 * Cloudflared installation info
 */
export interface CloudflaredInfo {
  installed: boolean;
  path: string | null;
}

/**
 * Check if cloudflared is installed and get its path
 */
export async function checkCloudflared(): Promise<CloudflaredInfo> {
  return invoke("check_cloudflared_command");
}

/**
 * Get tunnel metrics
 */
export async function getTunnelMetrics(
  creds: Credentials,
  accountId: string,
  tunnelId: string,
  timeInterval?: "24h" | "7d" | "30d"
): Promise<TunnelMetrics> {
  return invoke("get_tunnel_metrics", { creds, accountId, tunnelId, timeInterval: timeInterval || "24h" });
}

/**
 * Get zone/domain metrics
 */
export async function getZoneMetrics(
  creds: Credentials,
  zoneId: string,
  timeInterval?: "24h" | "7d" | "30d"
): Promise<ZoneMetrics> {
  return invoke("get_zone_metrics", { creds, zoneId, timeInterval: timeInterval || "24h" });
}

