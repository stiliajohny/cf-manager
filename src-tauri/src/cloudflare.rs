use serde::{Deserialize, Serialize};

const API_BASE: &str = "https://api.cloudflare.com/client/v4";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudflareAccount {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudflareZone {
    pub id: String,
    pub name: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudflareTunnel {
    pub id: String,
    pub name: String,
    pub status: String,
    pub created_at: String,
    #[serde(default)]
    pub deleted_at: Option<String>,
    #[serde(default)]
    pub token: Option<String>, // Token may be included in tunnel creation response
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TunnelMetrics {
    pub requests: u64,
    pub data_in_mb: f64,
    pub data_out_mb: f64,
    pub errors: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeSeriesPoint {
    pub date: String,
    pub requests: u64,
    pub cached_requests: u64,
    pub bytes: u64,
    pub cached_bytes: u64,
    pub uniques: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneMetrics {
    pub requests: u64,
    pub data_in_mb: f64,
    pub data_out_mb: f64,
    pub errors: u64,
    #[serde(default)]
    pub cached_requests: Option<u64>,
    #[serde(default)]
    pub cached_percent: Option<f64>,
    #[serde(default)]
    pub unique_visitors: Option<u64>,
    #[serde(default)]
    pub timeseries: Option<Vec<TimeSeriesPoint>>,
}

#[derive(Debug, Serialize, Deserialize)]
struct CloudflareError {
    code: Option<i64>,
    message: String,
}

pub struct CloudflareClient {
    client: reqwest::Client,
    auth_method: String,
    auth_header: Option<String>, // For Bearer token
    email: Option<String>,        // For email + API key
    api_key: Option<String>,      // For email + API key
}

/**
 * Format Cloudflare API errors into a user-friendly message
 */
fn format_cloudflare_error(status: u16, text: &str) -> String {
    // Try to parse as JSON to extract Cloudflare error messages
    if let Ok(json) = serde_json::from_str::<serde_json::Value>(text) {
        if let Some(errors) = json.get("errors").and_then(|e| e.as_array()) {
            if !errors.is_empty() {
                let error_messages: Vec<String> = errors
                    .iter()
                    .filter_map(|err| {
                        let code = err.get("code").and_then(|c| c.as_i64());
                        let message = err.get("message")
                            .and_then(|m| m.as_str())
                            .unwrap_or("Unknown error")
                            .to_string();
                        
                        if let Some(code) = code {
                            Some(format!("Error {}: {}", code, message))
                        } else {
                            Some(message)
                        }
                    })
                    .collect();
                
                if !error_messages.is_empty() {
                    return format!("HTTP {} - {}", status, error_messages.join("; "));
                }
            }
        }
        
        // If no errors array, try to get a message field
        if let Some(msg) = json.get("message").and_then(|m| m.as_str()) {
            return format!("HTTP {} - {}", status, msg);
        }
    }
    
    // Fallback to raw text or status code
    if text.is_empty() {
        format!("HTTP {} - Authentication failed. Please check your credentials.", status)
    } else if text.len() > 200 {
        format!("HTTP {} - {}", status, &text[..200])
    } else {
        format!("HTTP {} - {}", status, text)
    }
}

impl CloudflareClient {
    pub fn new(auth_method: &str, token: Option<&str>, email: Option<&str>, api_key: Option<&str>) -> anyhow::Result<Self> {
        let client = reqwest::Client::new();
        
        if auth_method == "token" {
            let token = token.ok_or_else(|| anyhow::anyhow!("API token is required"))?;
            if token.trim().is_empty() {
                return Err(anyhow::anyhow!("API token cannot be empty"));
            }
            Ok(Self {
                client,
                auth_method: "token".to_string(),
                auth_header: Some(format!("Bearer {}", token)),
                email: None,
                api_key: None,
            })
        } else {
            let email = email.ok_or_else(|| anyhow::anyhow!("Email address is required"))?;
            if email.trim().is_empty() {
                return Err(anyhow::anyhow!("Email address cannot be empty"));
            }
            let api_key = api_key.ok_or_else(|| anyhow::anyhow!("Global API key is required"))?;
            if api_key.trim().is_empty() {
                return Err(anyhow::anyhow!("Global API key cannot be empty"));
            }
            Ok(Self {
                client,
                auth_method: "key".to_string(),
                auth_header: None,
                email: Some(email.to_string()),
                api_key: Some(api_key.to_string()),
            })
        }
    }

    fn build_request(&self, method: reqwest::Method, url: &str) -> reqwest::RequestBuilder {
        let mut request = self.client.request(method, url);
        
        // Set authentication headers based on auth method
        if self.auth_method == "token" {
            if let Some(ref auth_header) = self.auth_header {
                request = request.header("Authorization", auth_header);
            }
        } else {
            // For email + API key, use X-Auth-Email and X-Auth-Key headers
            if let (Some(ref email), Some(ref api_key)) = (&self.email, &self.api_key) {
                request = request
                    .header("X-Auth-Email", email)
                    .header("X-Auth-Key", api_key);
            }
        }
        
        request.header("Content-Type", "application/json")
    }

    async fn get(&self, endpoint: &str) -> anyhow::Result<serde_json::Value> {
        let url = format!("{}{}", API_BASE, endpoint);
        let response = self.build_request(reqwest::Method::GET, &url)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    anyhow::anyhow!("Request timeout: Unable to connect to Cloudflare API. Please check your internet connection.")
                } else if e.is_connect() {
                    anyhow::anyhow!("Connection error: Unable to reach Cloudflare API. Please check your internet connection.")
                } else {
                    anyhow::anyhow!("Network error: {}", e)
                }
            })?;

        let status = response.status();
        let text = response.text().await?;

        if !status.is_success() {
            return Err(anyhow::anyhow!("{}", format_cloudflare_error(status.as_u16(), &text)));
        }

        let json: serde_json::Value = serde_json::from_str(&text)
            .map_err(|_| anyhow::anyhow!("Failed to parse API response"))?;
        
        if json["success"].as_bool().unwrap_or(false) {
            Ok(json)
        } else {
            // Extract error messages from the response
            // Use 400 as default status for API-level errors (when HTTP status is 200 but success=false)
            let error_status = if status.is_success() { 400 } else { status.as_u16() };
            let error_msg = format_cloudflare_error(error_status, &text);
            Err(anyhow::anyhow!("{}", error_msg))
        }
    }

    async fn post(&self, endpoint: &str, body: &serde_json::Value) -> anyhow::Result<serde_json::Value> {
        let url = format!("{}{}", API_BASE, endpoint);
        let response = self.build_request(reqwest::Method::POST, &url)
            .json(body)
            .send()
            .await?;

        let status = response.status();
        let text = response.text().await?;

        if !status.is_success() {
            return Err(anyhow::anyhow!("{}", format_cloudflare_error(status.as_u16(), &text)));
        }

        let json: serde_json::Value = serde_json::from_str(&text)
            .map_err(|_| anyhow::anyhow!("Failed to parse API response"))?;
        
        if json["success"].as_bool().unwrap_or(false) {
            Ok(json)
        } else {
            let error_msg = format_cloudflare_error(status.as_u16(), &text);
            Err(anyhow::anyhow!("{}", error_msg))
        }
    }

    async fn put(&self, endpoint: &str, body: &serde_json::Value) -> anyhow::Result<serde_json::Value> {
        let url = format!("{}{}", API_BASE, endpoint);
        let response = self.build_request(reqwest::Method::PUT, &url)
            .json(body)
            .send()
            .await?;

        let status = response.status();
        let text = response.text().await?;

        if !status.is_success() {
            return Err(anyhow::anyhow!("{}", format_cloudflare_error(status.as_u16(), &text)));
        }

        let json: serde_json::Value = serde_json::from_str(&text)
            .map_err(|_| anyhow::anyhow!("Failed to parse API response"))?;
        
        if json["success"].as_bool().unwrap_or(false) {
            Ok(json)
        } else {
            let error_msg = format_cloudflare_error(status.as_u16(), &text);
            Err(anyhow::anyhow!("{}", error_msg))
        }
    }

    async fn delete(&self, endpoint: &str) -> anyhow::Result<serde_json::Value> {
        let url = format!("{}{}", API_BASE, endpoint);
        let response = self.build_request(reqwest::Method::DELETE, &url)
            .send()
            .await?;

        let status = response.status();
        let text = response.text().await?;

        if !status.is_success() {
            return Err(anyhow::anyhow!("{}", format_cloudflare_error(status.as_u16(), &text)));
        }

        let json: serde_json::Value = serde_json::from_str(&text)
            .map_err(|_| anyhow::anyhow!("Failed to parse API response"))?;
        
        if json["success"].as_bool().unwrap_or(false) {
            Ok(json)
        } else {
            let error_msg = format_cloudflare_error(status.as_u16(), &text);
            Err(anyhow::anyhow!("{}", error_msg))
        }
    }

    /**
     * Validate authentication by fetching user info
     * For API tokens, use /user/tokens/verify
     * For email+API key, use /user
     */
    pub async fn validate_auth(&self, auth_method: &str) -> anyhow::Result<()> {
        if auth_method == "token" {
            self.get("/user/tokens/verify").await?;
        } else {
            // For email+API key, validate by fetching user info
            self.get("/user").await?;
        }
        Ok(())
    }

    /**
     * Get all Cloudflare accounts
     */
    pub async fn get_accounts(&self) -> anyhow::Result<Vec<CloudflareAccount>> {
        let json = self.get("/accounts").await?;
        let accounts: Vec<CloudflareAccount> = serde_json::from_value(
            json["result"].clone()
        )?;
        Ok(accounts)
    }

    /**
     * Get zones for an account
     * Note: Cloudflare API returns zones scoped to the authenticated account
     * The account_id parameter is kept for API consistency but not used in the endpoint
     */
    pub async fn get_zones(&self, _account_id: &str) -> anyhow::Result<Vec<CloudflareZone>> {
        let json = self.get("/zones").await?;
        let zones: Vec<CloudflareZone> = serde_json::from_value(
            json["result"].clone()
        )?;
        Ok(zones)
    }

    /**
     * Get tunnels for an account
     */
    pub async fn get_tunnels(&self, account_id: &str) -> anyhow::Result<Vec<CloudflareTunnel>> {
        let endpoint = format!("/accounts/{}/cfd_tunnel", account_id);
        println!("[CloudflareClient] Fetching tunnels from: {}", endpoint);
        let json = self.get(&endpoint).await?;
        
        // Log raw response structure
        if let Some(result) = json.get("result") {
            if let Some(result_array) = result.as_array() {
                println!("[CloudflareClient] API returned {} tunnels in result array", result_array.len());
            } else {
                println!("[CloudflareClient] API result is not an array: {:?}", result);
            }
        } else {
            println!("[CloudflareClient] No 'result' key in API response");
        }
        
        let tunnels: Vec<CloudflareTunnel> = serde_json::from_value(
            json["result"].clone()
        )?;
        
        println!("[CloudflareClient] Parsed {} tunnels from API response", tunnels.len());
        for (idx, tunnel) in tunnels.iter().enumerate() {
            println!("[CloudflareClient] Parsed tunnel #{}: id={}, name={}, status={}, created_at={}", 
                idx + 1, tunnel.id, tunnel.name, tunnel.status, tunnel.created_at);
        }
        
        Ok(tunnels)
    }

    /**
     * Get a single tunnel by ID
     */
    pub async fn get_tunnel(&self, account_id: &str, tunnel_id: &str) -> anyhow::Result<CloudflareTunnel> {
        let endpoint = format!("/accounts/{}/cfd_tunnel/{}", account_id, tunnel_id);
        let json = self.get(&endpoint).await?;
        let tunnel: CloudflareTunnel = serde_json::from_value(json["result"].clone())?;
        Ok(tunnel)
    }

    /**
     * Create a new tunnel
     * Use config_src: "cloudflare" for remotely managed tunnels (token-based)
     * Use config_src: "local" for locally managed tunnels (credentials file-based)
     * 
     * Note: The response may include a token field which can be used directly
     * without needing to call get_tunnel_token separately.
     */
    pub async fn create_tunnel(&self, account_id: &str, name: &str, config_src: Option<&str>) -> anyhow::Result<CloudflareTunnel> {
        let config_source = config_src.unwrap_or("cloudflare"); // Default to remotely managed
        let body = serde_json::json!({
            "name": name,
            "config_src": config_source
        });
        let json = self.post(&format!("/accounts/{}/cfd_tunnel", account_id), &body).await?;
        let mut tunnel: CloudflareTunnel = serde_json::from_value(json["result"].clone())?;
        
        // Check if token is included in the creation response
        if let Some(token) = json["result"]["token"].as_str() {
            tunnel.token = Some(token.to_string());
            println!("[create_tunnel] Token found in tunnel creation response");
        }
        
        Ok(tunnel)
    }

    /**
     * Get the connector token for a tunnel
     * This token can be used with: cloudflared tunnel run --token <token>
     * Endpoint: GET /accounts/{account_id}/cfd_tunnel/{tunnel_id}/token
     * 
     * Implements retry logic with exponential backoff since the token endpoint
     * may not be immediately available after tunnel creation.
     */
    pub async fn get_tunnel_token(&self, account_id: &str, tunnel_id: &str) -> anyhow::Result<String> {
        use std::time::Duration;
        use tokio::time::sleep;
        
        // Retry configuration
        const MAX_RETRIES: u32 = 5;
        const INITIAL_DELAY_MS: u64 = 500;
        
        let mut last_error: Option<anyhow::Error> = None;
        
        // Try with exponential backoff
        for attempt in 0..MAX_RETRIES {
            // Wait before retry (except first attempt)
            if attempt > 0 {
                let delay_ms = INITIAL_DELAY_MS * (1 << (attempt - 1)); // Exponential backoff: 500ms, 1s, 2s, 4s
                println!("[get_tunnel_token] Retry attempt {} after {}ms delay", attempt + 1, delay_ms);
                sleep(Duration::from_millis(delay_ms)).await;
            }
            
            // Try to get token from the token endpoint
            match self.try_get_token_from_endpoint(account_id, tunnel_id).await {
                Ok(token) => {
                    if attempt > 0 {
                        println!("[get_tunnel_token] Successfully obtained token on attempt {}", attempt + 1);
                    }
                    return Ok(token);
                }
                Err(e) => {
                    let error_msg = e.to_string();
                    println!("[get_tunnel_token] Attempt {} failed: {}", attempt + 1, error_msg);
                    last_error = Some(e);
                    
                    // If it's a 404 and we haven't exhausted retries, continue
                    if error_msg.contains("404") && attempt < MAX_RETRIES - 1 {
                        continue;
                    }
                    // For other errors, fail after retries
                    if attempt == MAX_RETRIES - 1 {
                        break;
                    }
                }
            }
        }
        
        // If all retries failed, return the last error
        Err(last_error.unwrap_or_else(|| anyhow::anyhow!("Failed to get tunnel token after {} attempts", MAX_RETRIES)))
    }
    
    /**
     * Try to get token from the token endpoint
     * Endpoint: GET /accounts/{account_id}/cfd_tunnel/{tunnel_id}/token
     */
    async fn try_get_token_from_endpoint(&self, account_id: &str, tunnel_id: &str) -> anyhow::Result<String> {
        let endpoint = format!("/accounts/{}/cfd_tunnel/{}/token", account_id, tunnel_id);
        let json = self.get(&endpoint).await?;
        
        // The response should contain the token
        // Try different possible response formats
        if let Some(token) = json["result"]["token"].as_str() {
            return Ok(token.to_string());
        }
        if let Some(token) = json["result"].as_str() {
            return Ok(token.to_string());
        }
        // Check if token is directly in result object
        if let Some(token) = json.get("result").and_then(|r| r.get("token")).and_then(|t| t.as_str()) {
            return Ok(token.to_string());
        }
        // Check if token is at root level
        if let Some(token) = json.get("token").and_then(|v| v.as_str()) {
            return Ok(token.to_string());
        }

        // Log the response for debugging
        eprintln!("Unexpected API response format: {}", serde_json::to_string_pretty(&json).unwrap_or_default());
        Err(anyhow::anyhow!("Failed to extract token from API response. Response format may have changed."))
    }

    /**
     * Delete a tunnel
     */
    pub async fn delete_tunnel(&self, account_id: &str, tunnel_id: &str) -> anyhow::Result<serde_json::Value> {
        let endpoint = format!("/accounts/{}/cfd_tunnel/{}", account_id, tunnel_id);
        println!("[CloudflareClient] DELETE request to: {}", endpoint);
        let response = self.delete(&endpoint).await?;
        println!("[CloudflareClient] DELETE response: {:?}", response);
        Ok(response)
    }

    /**
     * Configure tunnel ingress rules
     * For remotely managed tunnels, this configures the ingress rules in Cloudflare
     */
    pub async fn configure_tunnel_ingress(
        &self,
        account_id: &str,
        tunnel_id: &str,
        local_host: &str,
        local_port: u16,
        hostname: Option<&str>,
    ) -> anyhow::Result<()> {
        // Build ingress rules
        // Order matters: specific rules first, then catch-all, then 404 fallback
        // Important: A catch-all rule (no hostname) makes subsequent rules unreachable
        let mut ingress_rules = Vec::new();
        
        if let Some(host) = hostname {
            // When hostname is provided:
            // 1. Add specific hostname rule (routes matching hostname to local service)
            ingress_rules.push(serde_json::json!({
                "hostname": host,
                "service": format!("http://{}:{}", local_host, local_port)
            }));
            // 2. Add 404 fallback for unmatched hostnames (must be last)
            ingress_rules.push(serde_json::json!({
                "service": "http_status:404"
            }));
        } else {
            // When no hostname is provided:
            // 1. Add catch-all rule (routes all traffic to local service)
            // No 404 fallback needed - catch-all handles everything
            ingress_rules.push(serde_json::json!({
                "service": format!("http://{}:{}", local_host, local_port)
            }));
        }

        let body = serde_json::json!({
            "config": {
                "ingress": ingress_rules
            }
        });

        self.put(
            &format!("/accounts/{}/cfd_tunnel/{}/configurations", account_id, tunnel_id),
            &body,
        ).await?;
        
        Ok(())
    }

    /**
     * Create DNS record
     * For Cloudflare Tunnels, CNAME records must be proxied (orange cloud) to work correctly
     */
    pub async fn create_dns_record(
        &self,
        zone_id: &str,
        name: &str,
        content: &str,
        record_type: &str,
    ) -> anyhow::Result<()> {
        let mut body = serde_json::json!({
            "type": record_type,
            "name": name,
            "content": content,
            "ttl": 1, // Auto TTL
        });
        
        // For CNAME records (used with Cloudflare Tunnels), set proxied to true
        // This enables the orange cloud and routes traffic through Cloudflare's network
        if record_type == "CNAME" {
            body["proxied"] = serde_json::json!(true);
        }
        
        self.post(&format!("/zones/{}/dns_records", zone_id), &body).await?;
        Ok(())
    }

    /**
     * Delete DNS record by name and type
     * First finds the record, then deletes it
     */
    pub async fn delete_dns_record(
        &self,
        zone_id: &str,
        name: &str,
        record_type: &str,
    ) -> anyhow::Result<()> {
        // First, list DNS records to find the one we want to delete
        let endpoint = format!("/zones/{}/dns_records?name={}&type={}", zone_id, name, record_type);
        let json = self.get(&endpoint).await?;
        
        let records = json["result"].as_array()
            .ok_or_else(|| anyhow::anyhow!("Invalid DNS records response"))?;
        
        if records.is_empty() {
            println!("[delete_dns_record] No DNS record found for name '{}' type '{}' in zone '{}'", name, record_type, zone_id);
            return Ok(()); // Not an error if record doesn't exist
        }

        // Delete all matching records (there should typically be only one)
        for record in records {
            if let Some(record_id) = record.get("id").and_then(|id| id.as_str()) {
                let delete_endpoint = format!("/zones/{}/dns_records/{}", zone_id, record_id);
                println!("[delete_dns_record] Deleting DNS record '{}' (ID: {}) from zone '{}'", name, record_id, zone_id);
                self.delete(&delete_endpoint).await?;
                println!("[delete_dns_record] ✓ Successfully deleted DNS record '{}'", name);
            }
        }

        Ok(())
    }

    /**
     * Get tunnel metrics (simplified - actual API may differ)
     * time_interval: "24h", "7d", or "30d"
     */
    pub async fn get_tunnel_metrics(&self, account_id: &str, tunnel_id: &str, time_interval: &str) -> anyhow::Result<TunnelMetrics> {
        use std::time::{SystemTime, UNIX_EPOCH, Duration};
        
        // Calculate since timestamp based on time interval
        let since = {
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
            match time_interval {
                "24h" => {
                    let hours_ago = now - Duration::from_secs(24 * 60 * 60);
                    hours_ago.as_secs()
                },
                "7d" => {
                    let days_ago = now - Duration::from_secs(7 * 24 * 60 * 60);
                    days_ago.as_secs()
                },
                "30d" => {
                    let days_ago = now - Duration::from_secs(30 * 24 * 60 * 60);
                    days_ago.as_secs()
                },
                _ => {
                    let hours_ago = now - Duration::from_secs(24 * 60 * 60);
                    hours_ago.as_secs()
                }
            }
        };

        // Note: Cloudflare Analytics API structure may vary
        // This is a simplified implementation
        // The API may support since/until query parameters for time ranges
        let endpoint = format!("/accounts/{}/cfd_tunnel/{}/analytics?since={}", account_id, tunnel_id, since);
        let json = self.get(&endpoint).await?;
        
        // Parse metrics from response (adjust based on actual API response)
        let metrics = TunnelMetrics {
            requests: json["result"]["requests"].as_u64().unwrap_or(0),
            data_in_mb: json["result"]["data_in_mb"].as_f64().unwrap_or(0.0),
            data_out_mb: json["result"]["data_out_mb"].as_f64().unwrap_or(0.0),
            errors: json["result"]["errors"].as_u64().unwrap_or(0),
        };
        
        Ok(metrics)
    }

    /**
     * Get zone/domain metrics
     * time_interval: "24h", "7d", or "30d"
     */
    pub async fn get_zone_metrics(&self, zone_id: &str, time_interval: &str) -> anyhow::Result<ZoneMetrics> {
        use std::time::{SystemTime, UNIX_EPOCH, Duration};
        
        // Calculate since timestamp based on time interval
        let since = {
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
            match time_interval {
                "24h" => {
                    let hours_ago = now - Duration::from_secs(24 * 60 * 60);
                    hours_ago.as_secs()
                },
                "7d" => {
                    let days_ago = now - Duration::from_secs(7 * 24 * 60 * 60);
                    days_ago.as_secs()
                },
                "30d" => {
                    let days_ago = now - Duration::from_secs(30 * 24 * 60 * 60);
                    days_ago.as_secs()
                },
                _ => {
                    let hours_ago = now - Duration::from_secs(24 * 60 * 60);
                    hours_ago.as_secs()
                }
            }
        };

        // Use Cloudflare GraphQL Analytics API (REST API is deprecated)
        // Convert since timestamp to ISO 8601 date format for GraphQL
        use chrono::{Utc, TimeZone};
        let since_date = Utc.timestamp_opt(since as i64, 0).unwrap();
        let until_date = Utc::now();
        
        // GraphQL query for zone analytics
        // Use hourly data for 24h view, daily data for 7d/30d views
        let query = if time_interval == "24h" {
            // For hourly queries, use date filters (same as daily) but with httpRequests1hGroups
            // The API groups by hour automatically when using httpRequests1hGroups
            // The date dimension will contain the full datetime (ISO 8601 with time) for hourly data
            let date_from = since_date.format("%Y-%m-%d").to_string();
            let date_to = until_date.format("%Y-%m-%d").to_string();
            
            println!("[get_zone_metrics] Hourly query - date range: {} to {}", date_from, date_to);
            
            format!(r#"
                {{
                    viewer {{
                        zones(filter: {{ zoneTag: "{}" }}) {{
                            httpRequests1hGroups(
                                limit: 100
                                filter: {{
                                    date_geq: "{}"
                                    date_leq: "{}"
                                }}
                                orderBy: [date_ASC]
                            ) {{
                                dimensions {{
                                    date
                                }}
                                sum {{
                                    requests
                                    cachedRequests
                                    bytes
                                    cachedBytes
                                }}
                                uniq {{
                                    uniques
                                }}
                            }}
                        }}
                    }}
                }}
            "#, zone_id, date_from, date_to)
        } else {
            // For daily queries, use date filters and dimensions
            let date_from = since_date.format("%Y-%m-%d").to_string();
            let date_to = until_date.format("%Y-%m-%d").to_string();
            
            println!("[get_zone_metrics] Daily query - date range: {} to {}", date_from, date_to);
            
            format!(r#"
                {{
                    viewer {{
                        zones(filter: {{ zoneTag: "{}" }}) {{
                            httpRequests1dGroups(
                                limit: 10000
                                filter: {{
                                    date_geq: "{}"
                                    date_leq: "{}"
                                }}
                                orderBy: [date_ASC]
                            ) {{
                                dimensions {{
                                    date
                                }}
                                sum {{
                                    requests
                                    cachedRequests
                                    bytes
                                    cachedBytes
                                }}
                                uniq {{
                                    uniques
                                }}
                            }}
                        }}
                    }}
                }}
            "#, zone_id, date_from, date_to)
        };

        let graphql_body = serde_json::json!({
            "query": query
        });

        println!("[get_zone_metrics] Fetching metrics via GraphQL for zone: {} (interval: {})", zone_id, time_interval);
        
        // Use GraphQL endpoint
        let url = format!("{}/graphql", API_BASE);
        let response = self.build_request(reqwest::Method::POST, &url)
            .json(&graphql_body)
            .send()
            .await?;

        let status = response.status();
        let text = response.text().await?;

        if !status.is_success() {
            let error_msg = format!("HTTP {} - {}", status.as_u16(), text);
            println!("[get_zone_metrics] GraphQL API request failed: {}", error_msg);
            return Err(anyhow::anyhow!("{}", error_msg));
        }

        let json: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| anyhow::anyhow!("Failed to parse GraphQL response: {}", e))?;

        println!("[get_zone_metrics] GraphQL API response received");

        // Check for GraphQL errors
        if let Some(errors) = json.get("errors").and_then(|e| e.as_array()) {
            let error_msg = errors.iter()
                .map(|e| e["message"].as_str().unwrap_or("Unknown error"))
                .collect::<Vec<_>>()
                .join(", ");
            println!("[get_zone_metrics] GraphQL errors: {}", error_msg);
            return Err(anyhow::anyhow!("GraphQL errors: {}", error_msg));
        }

        // Parse GraphQL response
        let zones = json["data"]["viewer"]["zones"].as_array();
        let zone_data = zones.and_then(|z| z.first());
        
        if zone_data.is_none() {
            println!("[get_zone_metrics] No zone data found in response");
            return Ok(ZoneMetrics {
                requests: 0,
                data_in_mb: 0.0,
                data_out_mb: 0.0,
                errors: 0,
                cached_requests: Some(0),
                cached_percent: None,
                unique_visitors: None,
                timeseries: None,
            });
        }

        // Get the appropriate groups based on time interval
        let groups_key = if time_interval == "24h" {
            "httpRequests1hGroups"
        } else {
            "httpRequests1dGroups"
        };
        let groups = zone_data.unwrap()[groups_key].as_array();
        
        if groups.is_none() || groups.unwrap().is_empty() {
            println!("[get_zone_metrics] No metrics data found for the time period");
            return Ok(ZoneMetrics {
                requests: 0,
                data_in_mb: 0.0,
                data_out_mb: 0.0,
                errors: 0,
                cached_requests: Some(0),
                cached_percent: None,
                unique_visitors: None,
                timeseries: None,
            });
        }

        let groups_array = groups.unwrap();
        println!("[get_zone_metrics] Processing {} data groups", groups_array.len());

        // Aggregate metrics from all groups and build timeseries
        let mut total_requests = 0u64;
        let mut total_cached_requests = 0u64;
        let mut total_bytes = 0u64;
        let total_errors = 0u64;
        let mut max_uniques = 0u64;
        let mut timeseries_data: Vec<TimeSeriesPoint> = Vec::new();

        for group in groups_array {
            let sum = &group["sum"];
            // For both hourly and daily queries, use date dimension
            // The date field for hourly queries contains the full datetime (ISO 8601 with time)
            let date = group["dimensions"]["date"].as_str().unwrap_or("").to_string();
            
            println!("[get_zone_metrics] Processing data point - date: {}, interval: {}", date, time_interval);
            
            let requests = sum["requests"].as_u64().unwrap_or(0);
            let cached_requests = sum["cachedRequests"].as_u64().unwrap_or(0);
            let bytes = sum["bytes"].as_u64().unwrap_or(0);
            let cached_bytes = sum["cachedBytes"].as_u64().unwrap_or(0);
            let uniques = group["uniq"]["uniques"].as_u64().unwrap_or(0);
            
            total_requests += requests;
            total_cached_requests += cached_requests;
            total_bytes += bytes;
            
            // Note: Error calculation from status codes would require additional query
            // For now, we'll set errors to 0 as the GraphQL API structure may vary
            // Errors can be calculated separately if needed using responseStatusMap in a different query
            
            // Track maximum uniques (approximation for unique visitors)
            if uniques > max_uniques {
                max_uniques = uniques;
            }
            
            // Build timeseries data
            if !date.is_empty() {
                timeseries_data.push(TimeSeriesPoint {
                    date,
                    requests,
                    cached_requests,
                    bytes,
                    cached_bytes,
                    uniques,
                });
            }
        }

        // Convert bytes to MB
        let data_in_mb = (total_bytes as f64) / 1_048_576.0;
        let data_out_mb = (total_bytes as f64) / 1_048_576.0; // GraphQL doesn't separate in/out, using total
        
        let cached_percent = if total_requests > 0 {
            Some((total_cached_requests as f64 / total_requests as f64) * 100.0)
        } else {
            None
        };

        println!("[get_zone_metrics] Aggregated metrics - requests: {}, cached: {}, bytes: {}MB, errors: {}, uniques: {}", 
            total_requests, total_cached_requests, data_in_mb, total_errors, max_uniques);

        let metrics = ZoneMetrics {
            requests: total_requests,
            data_in_mb: data_in_mb,
            data_out_mb: data_out_mb,
            errors: total_errors,
            cached_requests: Some(total_cached_requests),
            cached_percent,
            unique_visitors: if max_uniques > 0 { Some(max_uniques) } else { None },
            timeseries: if timeseries_data.is_empty() { None } else { Some(timeseries_data) },
        };
        
        Ok(metrics)
    }
}

