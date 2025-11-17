/**
 * Type definitions for Cloudflare Tunnel Manager
 */

export interface CloudflareAccount {
  id: string;
  name: string;
}

export interface CloudflareZone {
  id: string;
  name: string;
  status: string;
}

export interface TunnelInfo {
  id: string;
  name: string;
  status: string;
  is_running: boolean;
  local_host: string;
  local_port: number;
  domain?: string;
  subdomain?: string;
  hostname?: string;
  created_at: string;
}

export interface TunnelMetrics {
  requests: number;
  data_in_mb: number;
  data_out_mb: number;
  errors: number;
}

export interface ZoneMetrics {
  requests: number;
  data_in_mb: number;
  data_out_mb: number;
  errors: number;
  cached_requests?: number;
  cached_percent?: number;
  unique_visitors?: number;
  timeseries?: Array<{
    date: string;
    requests: number;
    cached_requests: number;
    bytes: number;
    cached_bytes: number;
    uniques: number;
  }>;
}

export interface Credentials {
  auth_method: "token" | "key";
  token?: string;
  email?: string;
  api_key?: string;
}

export interface AuthRequest {
  auth_method: "token" | "key";
  token?: string;
  email?: string;
  api_key?: string;
  remember: boolean;
}

export interface CreateTunnelRequest {
  name: string;
  account_id: string;
  local_host: string;
  local_port: number;
  domain?: string;
  subdomain?: string;
  zone_id?: string;
  auto_start?: boolean;
}

