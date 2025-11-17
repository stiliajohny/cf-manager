use crate::cloudflare::{CloudflareClient, CloudflareAccount, CloudflareZone, CloudflareTunnel, TunnelMetrics, ZoneMetrics};
use crate::keychain::{Credentials, save_credentials, load_credentials};
use crate::tunnel::{TunnelConfig, check_cloudflared, CloudflaredInfo, start_tunnel, stop_tunnel, is_tunnel_running, 
                    save_tunnel_config, load_tunnel_config, list_tunnel_configs, delete_tunnel_config, cleanup_tunnel_connections,
                    force_kill_tunnel_processes, perform_multi_stage_cleanup, CleanupResult};
use serde::{Deserialize, Serialize};
use tauri::AppHandle;

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthRequest {
    pub auth_method: String,
    pub token: Option<String>,
    pub email: Option<String>,
    pub api_key: Option<String>,
    pub remember: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateTunnelRequest {
    pub name: String,
    pub account_id: String,
    pub local_host: String,
    pub local_port: u16,
    pub domain: Option<String>,
    pub subdomain: Option<String>,
    pub zone_id: Option<String>,
    #[serde(default)]
    pub auto_start: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TunnelInfo {
    pub id: String,
    pub name: String,
    pub status: String,
    pub is_running: bool,
    pub local_host: String,
    pub local_port: u16,
    pub domain: Option<String>,
    pub subdomain: Option<String>,
    pub hostname: Option<String>,
    pub created_at: String,
}

/**
 * Authenticate with Cloudflare
 */
#[tauri::command]
pub async fn authenticate(request: AuthRequest) -> Result<(), String> {
    let client = CloudflareClient::new(
        &request.auth_method,
        request.token.as_deref(),
        request.email.as_deref(),
        request.api_key.as_deref(),
    ).map_err(|e| e.to_string())?;

    // Validate authentication
    client.validate_auth(&request.auth_method).await.map_err(|e| e.to_string())?;

    // Save credentials if remember is true
    if request.remember {
        let creds = Credentials {
            auth_method: request.auth_method,
            token: request.token,
            email: request.email,
            api_key: request.api_key,
        };
        save_credentials(&creds).map_err(|e| e.to_string())?;
    }

    Ok(())
}

/**
 * Load saved credentials
 */
#[tauri::command]
pub async fn load_credentials_command() -> Result<Option<Credentials>, String> {
    load_credentials().map_err(|e| e.to_string())
}

/**
 * Save credentials
 */
#[tauri::command]
pub async fn save_credentials_command(creds: Credentials) -> Result<(), String> {
    save_credentials(&creds).map_err(|e| e.to_string())
}

/**
 * Delete credentials from keychain
 */
#[tauri::command]
pub async fn delete_credentials_command() -> Result<(), String> {
    crate::keychain::delete_credentials().map_err(|e| e.to_string())
}

/**
 * Get Cloudflare accounts
 */
#[tauri::command]
pub async fn get_accounts(creds: Credentials) -> Result<Vec<CloudflareAccount>, String> {
    let client = CloudflareClient::new(
        &creds.auth_method,
        creds.token.as_deref(),
        creds.email.as_deref(),
        creds.api_key.as_deref(),
    ).map_err(|e| e.to_string())?;

    client.get_accounts().await.map_err(|e| e.to_string())
}

/**
 * Get zones for an account
 */
#[tauri::command]
pub async fn get_zones(creds: Credentials, account_id: String) -> Result<Vec<CloudflareZone>, String> {
    let client = CloudflareClient::new(
        &creds.auth_method,
        creds.token.as_deref(),
        creds.email.as_deref(),
        creds.api_key.as_deref(),
    ).map_err(|e| e.to_string())?;

    client.get_zones(&account_id).await.map_err(|e| e.to_string())
}

/**
 * Get tunnels from Cloudflare account only (no local configs)
 */
#[tauri::command]
pub async fn get_tunnels(
    app: AppHandle,
    creds: Credentials,
    account_id: String,
) -> Result<Vec<TunnelInfo>, String> {
    let client = CloudflareClient::new(
        &creds.auth_method,
        creds.token.as_deref(),
        creds.email.as_deref(),
        creds.api_key.as_deref(),
    ).map_err(|e| e.to_string())?;

    // Get tunnels from Cloudflare API only
    let api_tunnels = client.get_tunnels(&account_id).await.map_err(|e| e.to_string())?;
    let total_tunnels = api_tunnels.len();
    println!("[get_tunnels] Fetched {} tunnels from Cloudflare API for account {}", total_tunnels, account_id);
    
    // Filter out deleted tunnels (deleted_at is not null)
    let active_tunnels: Vec<CloudflareTunnel> = api_tunnels.into_iter()
        .filter(|t| t.deleted_at.is_none())
        .collect();
    let deleted_count = total_tunnels - active_tunnels.len();
    println!("[get_tunnels] Found {} active tunnels ({} deleted tunnels filtered out)", 
        active_tunnels.len(), deleted_count);
    
    for (idx, tunnel) in active_tunnels.iter().enumerate() {
        println!("[get_tunnels] Active Tunnel #{}: id={}, name={}, status={}", idx + 1, tunnel.id, tunnel.name, tunnel.status);
    }

    // Get local configs only for enriching existing Cloudflare tunnels (optional)
    let local_configs = list_tunnel_configs(&app).unwrap_or_default();
    println!("[get_tunnels] Found {} local tunnel configs", local_configs.len());
    for (idx, config) in local_configs.iter().enumerate() {
        println!("[get_tunnels] Local Config #{}: tunnel_id={}, name={}, local_host={}, local_port={}", 
            idx + 1, config.tunnel_id, config.name, config.local_host, config.local_port);
    }

    // Convert API tunnels to TunnelInfo, deduplicate by tunnel ID
    let mut tunnel_infos: Vec<TunnelInfo> = Vec::new();
    let mut seen_ids: std::collections::HashSet<String> = std::collections::HashSet::new();
    
    for api_tunnel in active_tunnels {
        // Skip if we've already seen this tunnel ID (deduplication)
        if seen_ids.contains(&api_tunnel.id) {
            println!("[get_tunnels] Skipping duplicate tunnel: id={}, name={}", api_tunnel.id, api_tunnel.name);
            continue;
        }
        seen_ids.insert(api_tunnel.id.clone());
        
        // Optionally enrich with local config if it exists (for local_host, local_port, domain, etc.)
        let local_config = local_configs.iter().find(|c| c.tunnel_id == api_tunnel.id);
        let has_local_config = local_config.is_some();
        if has_local_config {
            println!("[get_tunnels] Enriching tunnel {} with local config", api_tunnel.id);
        }
        
        // Check if tunnel is currently running locally
        let is_running = is_tunnel_running(&api_tunnel.id);
        
        let info = TunnelInfo {
            id: api_tunnel.id.clone(),
            name: api_tunnel.name.clone(),
            status: api_tunnel.status.clone(),
            is_running,
            // Use local config values if available, otherwise use defaults
            local_host: local_config.map(|c| c.local_host.clone()).unwrap_or_else(|| "localhost".to_string()),
            local_port: local_config.map(|c| c.local_port).unwrap_or(3000),
            domain: local_config.and_then(|c| c.domain.clone()),
            subdomain: local_config.and_then(|c| c.subdomain.clone()),
            hostname: local_config.and_then(|c| c.hostname.clone()),
            created_at: api_tunnel.created_at.clone(),
        };
        
        println!("[get_tunnels] Adding tunnel: id={}, name={}, status={}, is_running={}, has_local_config={}", 
            info.id, info.name, info.status, info.is_running, has_local_config);
        tunnel_infos.push(info);
    }

    println!("[get_tunnels] Returning {} unique tunnels to frontend", tunnel_infos.len());
    Ok(tunnel_infos)
}

/**
 * Create a new tunnel via API and get token
 * Uses remotely managed tunnels (token-based) by default
 */
#[tauri::command]
pub async fn create_tunnel(
    app: AppHandle,
    creds: Credentials,
    request: CreateTunnelRequest,
) -> Result<TunnelInfo, String> {
    use crate::utils::get_app_data_dir;
    
    // Step 1: Prepare local directories
    let app_data = get_app_data_dir(&app)
        .map_err(|e| format!("Failed to access application data directory: {}. Please check file system permissions.", e))?;
    let tunnels_dir = app_data.join("tunnels");
    std::fs::create_dir_all(&tunnels_dir)
        .map_err(|e| format!("Failed to create tunnels directory: {}. Please check file system permissions.", e))?;

    // Step 2: Initialize Cloudflare client
    let client = CloudflareClient::new(
        &creds.auth_method,
        creds.token.as_deref(),
        creds.email.as_deref(),
        creds.api_key.as_deref(),
    ).map_err(|e| {
        let error_msg = e.to_string();
        if error_msg.contains("required") || error_msg.contains("empty") {
            format!("Authentication error: {}. Please check your credentials and try logging in again.", error_msg)
        } else {
            format!("Failed to initialize Cloudflare client: {}. Please verify your credentials.", error_msg)
        }
    })?;

    // Step 3: Create tunnel via API (remotely managed - uses config_src: "cloudflare")
    println!("[create_tunnel] Step 3: Creating tunnel '{}' in account '{}'", request.name, request.account_id);
    let tunnel = client.create_tunnel(&request.account_id, &request.name, Some("cloudflare"))
        .await.map_err(|e| {
            let error_msg = e.to_string();
            let mut enhanced_msg = format!("Failed to create tunnel '{}' in Cloudflare:", request.name);
            
            if error_msg.contains("401") || error_msg.contains("403") {
                enhanced_msg.push_str("\n\n• Authentication failed. Your API token or credentials may be invalid or expired.");
                enhanced_msg.push_str("\n• Please verify your credentials have the 'Cloudflare Tunnel - Edit' permission.");
                enhanced_msg.push_str("\n• Try logging out and logging back in.");
            } else if error_msg.contains("404") {
                enhanced_msg.push_str(&format!("\n\n• Account ID '{}' not found or you don't have access to it.", request.account_id));
                enhanced_msg.push_str("\n• Please verify you're using the correct account.");
            } else if error_msg.contains("409") || error_msg.contains("already exists") || error_msg.contains("duplicate") {
                enhanced_msg.push_str(&format!("\n\n• A tunnel with the name '{}' already exists.", request.name));
                enhanced_msg.push_str("\n• Please choose a different name for your tunnel.");
            } else if error_msg.contains("timeout") || error_msg.contains("connection") {
                enhanced_msg.push_str("\n\n• Network connection issue. Please check your internet connection.");
                enhanced_msg.push_str("\n• Cloudflare API may be temporarily unavailable.");
            } else if error_msg.contains("400") {
                enhanced_msg.push_str("\n\n• Invalid request. Please check:");
                enhanced_msg.push_str(&format!("\n  - Tunnel name: '{}' (must be valid)", request.name));
                enhanced_msg.push_str(&format!("\n  - Account ID: '{}'", request.account_id));
            } else {
                enhanced_msg.push_str(&format!("\n\nError details: {}", error_msg));
            }
            
            enhanced_msg
        })?;

    // Validate tunnel was created successfully
    let tunnel_id = tunnel.id.clone();
    if tunnel_id.is_empty() {
        return Err(format!("Tunnel '{}' was created but tunnel ID is empty. This should not happen.", request.name));
    }
    println!("[create_tunnel] ✓ Tunnel created successfully with ID: {}", tunnel_id);

    // Step 4: Get tunnel token for running the tunnel
    // First check if token was included in the creation response
    let tunnel_token = if let Some(token) = tunnel.token {
        println!("[create_tunnel] Using token from tunnel creation response");
        token
    } else {
        // If not in creation response, fetch it from the token endpoint
        client.get_tunnel_token(&request.account_id, &tunnel_id)
            .await.map_err(|e| {
                let error_msg = e.to_string();
                let mut enhanced_msg = format!("Tunnel '{}' was created successfully, but failed to get connector token:", request.name);
                
                if error_msg.contains("404") {
                    enhanced_msg.push_str(&format!("\n\n• Tunnel '{}' was created but token endpoint not found.", tunnel_id));
                    enhanced_msg.push_str("\n• This may be a temporary API issue. The tunnel exists in Cloudflare.");
                    enhanced_msg.push_str("\n• You can manually retrieve the connector token from the Cloudflare dashboard.");
                } else if error_msg.contains("401") || error_msg.contains("403") {
                    enhanced_msg.push_str("\n\n• Authentication failed when requesting connector token.");
                    enhanced_msg.push_str("\n• Your API token may not have sufficient permissions.");
                    enhanced_msg.push_str("\n• Required permission: 'Cloudflare Tunnel - Edit'");
                } else if error_msg.contains("Failed to extract token") {
                    enhanced_msg.push_str("\n\n• The API response format may have changed.");
                    enhanced_msg.push_str("\n• You can manually retrieve the connector token from the Cloudflare dashboard.");
                    enhanced_msg.push_str(&format!("\n• Tunnel ID: {}", tunnel_id));
                } else {
                    enhanced_msg.push_str(&format!("\n\nError details: {}", error_msg));
                }
                
                enhanced_msg.push_str("\n\nNote: The tunnel was created successfully. You can add the token manually later.");
                enhanced_msg
            })?
    };

    // Step 5: Generate hostname if domain and subdomain provided
    let hostname = if let (Some(domain), Some(subdomain)) = (&request.domain, &request.subdomain) {
        Some(format!("{}.{}", subdomain, domain))
    } else {
        None
    };

    // Step 5.5: Configure ingress rules for the tunnel
    client.configure_tunnel_ingress(
        &request.account_id,
        &tunnel_id,
        &request.local_host,
        request.local_port,
        hostname.as_deref(),
    )
    .await
    .map_err(|e| {
        let error_msg = e.to_string();
        let mut enhanced_msg = format!("Tunnel '{}' was created successfully, but failed to configure ingress rules:", request.name);
        
        if error_msg.contains("401") || error_msg.contains("403") {
            enhanced_msg.push_str("\n\n• Authentication failed when configuring ingress rules.");
            enhanced_msg.push_str("\n• Your API token may not have sufficient permissions.");
            enhanced_msg.push_str("\n• Required permission: 'Cloudflare Tunnel - Edit'");
        } else if error_msg.contains("404") {
            enhanced_msg.push_str(&format!("\n\n• Tunnel '{}' was created but configuration endpoint not found.", tunnel_id));
            enhanced_msg.push_str("\n• This may be a temporary API issue. The tunnel exists in Cloudflare.");
            enhanced_msg.push_str("\n• You can manually configure ingress rules from the Cloudflare dashboard.");
        } else {
            enhanced_msg.push_str(&format!("\n\nError details: {}", error_msg));
        }
        
        enhanced_msg.push_str("\n\nNote: The tunnel was created successfully. You can configure ingress rules manually from the Cloudflare dashboard.");
        enhanced_msg
    })?;

    // Step 6: Create DNS record if needed
    // IMPORTANT: Only create DNS record AFTER tunnel is successfully created and configured
    if let (Some(zone_id), Some(hostname)) = (request.zone_id, &hostname) {
        // Validate tunnel_id is available before creating DNS record
        if tunnel_id.is_empty() {
            return Err(format!("Cannot create DNS record: Tunnel ID is empty. Tunnel creation may have failed."));
        }
        
        println!("[create_tunnel] Step 6: Creating DNS record for hostname '{}' in zone '{}'", hostname, zone_id);
        
        // For Cloudflare Tunnels, we typically create a CNAME record pointing to the tunnel
        // The content is usually in format: {tunnel-id}.cfargotunnel.com
        // The DNS record name should be just the subdomain, not the full hostname
        let cname_content = format!("{}.cfargotunnel.com", tunnel_id);
        
        // Extract subdomain from hostname (e.g., "api.example.com" -> "api")
        let dns_record_name = if let Some(subdomain) = request.subdomain.as_ref() {
            if subdomain.is_empty() {
                return Err(format!("Subdomain cannot be empty when creating DNS record for hostname '{}'", hostname));
            }
            subdomain.clone()
        } else {
            // Fallback: extract subdomain from hostname if subdomain wasn't provided
            hostname.split('.').next().unwrap_or(hostname).to_string()
        };
        
        // Validate DNS record name is valid
        if dns_record_name.is_empty() {
            return Err(format!("Cannot create DNS record: Subdomain is empty for hostname '{}'", hostname));
        }
        
        println!("[create_tunnel] Creating CNAME record: '{}' -> '{}' (proxied)", dns_record_name, cname_content);
        
        client.create_dns_record(&zone_id, &dns_record_name, &cname_content, "CNAME")
            .await.map_err(|e| {
                let error_msg = e.to_string();
                let mut enhanced_msg = format!("Tunnel '{}' (ID: {}) was created successfully, but failed to create DNS record for '{}':", 
                    request.name, tunnel_id, hostname);
                
                if error_msg.contains("already exists") || error_msg.contains("duplicate") {
                    enhanced_msg.push_str(&format!("\n\n• A DNS record for '{}' already exists in zone '{}'.", hostname, zone_id));
                    enhanced_msg.push_str("\n• You may need to update or delete the existing record manually.");
                    enhanced_msg.push_str(&format!("\n• Expected CNAME: {} -> {}", dns_record_name, cname_content));
                } else if error_msg.contains("401") || error_msg.contains("403") {
                    enhanced_msg.push_str("\n\n• Insufficient permissions to create DNS records.");
                    enhanced_msg.push_str("\n• Your API token needs 'DNS - Edit' permission for the zone.");
                } else if error_msg.contains("404") {
                    enhanced_msg.push_str(&format!("\n\n• Zone '{}' not found or you don't have access to it.", zone_id));
                } else {
                    enhanced_msg.push_str(&format!("\n\nError details: {}", error_msg));
                }
                
                enhanced_msg.push_str(&format!("\n\nNote: The tunnel '{}' (ID: {}) was created successfully.", request.name, tunnel_id));
                enhanced_msg.push_str("\n• You can create the DNS record manually from the Cloudflare dashboard.");
                enhanced_msg.push_str(&format!("\n• DNS record details: Type=CNAME, Name={}, Content={}, Proxied=true", 
                    dns_record_name, cname_content));
                enhanced_msg
            })?;
        
        println!("[create_tunnel] ✓ DNS record created successfully: '{}' -> '{}' (proxied)", dns_record_name, cname_content);
    } else {
        println!("[create_tunnel] Step 6: Skipping DNS record creation (zone_id or hostname not provided)");
    }

    // Step 7: Save tunnel config locally with token
    let credentials_path = tunnels_dir.join(format!("{}.json", tunnel_id));
    let tunnel_config = TunnelConfig {
        tunnel_id: tunnel_id.clone(),
        name: request.name.clone(),
        account_id: request.account_id,
        local_host: request.local_host,
        local_port: request.local_port,
        domain: request.domain,
        subdomain: request.subdomain,
        hostname: hostname.clone(),
        credentials_path: credentials_path.clone(),
        token: Some(tunnel_token),
    };

    save_tunnel_config(&tunnel_config, &app)
        .map_err(|e| format!("Tunnel created successfully, but failed to save local configuration: {}. The tunnel exists in Cloudflare but local settings were not saved.", e))?;

    // Step 8: Auto-start tunnel if requested
    let is_running = if request.auto_start {
        match start_tunnel(&tunnel_config) {
            Ok(_) => {
                println!("[create_tunnel] Successfully started tunnel {}", tunnel_id);
                true
            }
            Err(e) => {
                // Log error but don't fail the entire operation
                eprintln!("[create_tunnel] Failed to auto-start tunnel {}: {}", tunnel_id, e);
                false
            }
        }
    } else {
        false
    };

    let info = TunnelInfo {
        id: tunnel_id,
        name: tunnel.name.clone(),
        status: tunnel.status.clone(),
        is_running,
        local_host: tunnel_config.local_host,
        local_port: tunnel_config.local_port,
        domain: tunnel_config.domain,
        subdomain: tunnel_config.subdomain,
        hostname: tunnel_config.hostname,
        created_at: tunnel.created_at.clone(),
    };

    Ok(info)
}

/**
 * Start a tunnel
 */
#[tauri::command]
pub async fn start_tunnel_command(
    app: AppHandle,
    tunnel_id: String,
) -> Result<(), String> {
    let tunnel_config = load_tunnel_config(&tunnel_id, &app)
        .map_err(|e| e.to_string())?;

    start_tunnel(&tunnel_config).map_err(|e| e.to_string())
}

/**
 * Stop a tunnel
 */
#[tauri::command]
pub async fn stop_tunnel_command(tunnel_id: String) -> Result<(), String> {
    stop_tunnel(&tunnel_id).map_err(|e| e.to_string())
}

/**
 * Check if cloudflared origin certificate exists
 * Origin certificates are required for locally managed tunnels
 * Cloudflared checks these locations in order:
 * - ~/.cloudflared/cert.pem
 * - ~/.cloudflare-warp/cert.pem
 * - ~/cloudflare-warp/cert.pem
 * - /etc/cloudflared/cert.pem
 * - /usr/local/etc/cloudflared/cert.pem
 */
fn check_origin_cert_exists() -> bool {
    use std::path::PathBuf;
    use std::env;
    
    // Get home directory from environment variable
    let home_dir = match env::var("HOME") {
        Ok(home) => PathBuf::from(home),
        Err(_) => {
            println!("[check_origin_cert] Could not determine home directory from $HOME");
            return false;
        }
    };
    
    // List of possible origin cert paths
    let cert_paths = vec![
        home_dir.join(".cloudflared").join("cert.pem"),
        home_dir.join(".cloudflare-warp").join("cert.pem"),
        home_dir.join("cloudflare-warp").join("cert.pem"),
        PathBuf::from("/etc/cloudflared/cert.pem"),
        PathBuf::from("/usr/local/etc/cloudflared/cert.pem"),
    ];
    
    // Check each path
    for path in &cert_paths {
        if path.exists() {
            println!("[check_origin_cert] ✓ Found origin cert at: {}", path.display());
            return true;
        }
    }
    
    println!("[check_origin_cert] ✗ No origin certificate found in standard locations");
    false
}

/**
 * Delete a tunnel
 * Uses multi-stage cleanup to stop all active connections before deletion
 */
#[tauri::command]
pub async fn delete_tunnel_command(
    app: AppHandle,
    creds: Credentials,
    account_id: String,
    tunnel_id: String,
) -> Result<(), String> {
    println!("[delete_tunnel] ===== Starting tunnel deletion process =====");
    println!("[delete_tunnel] Tunnel ID: {}", tunnel_id);
    println!("[delete_tunnel] Account ID: {}", account_id);
    println!("[delete_tunnel] Auth method: {}", creds.auth_method);
    
    // Step 1: Load tunnel config to get credentials/token and DNS info
    println!("[delete_tunnel] Step 1: Loading tunnel configuration...");
    let tunnel_config = load_tunnel_config(&tunnel_id, &app).ok();
    let credentials_path = tunnel_config.as_ref().map(|config| &config.credentials_path);
    let token = tunnel_config.as_ref().and_then(|config| config.token.as_deref());
    let hostname = tunnel_config.as_ref().and_then(|config| config.hostname.as_ref());
    let subdomain = tunnel_config.as_ref().and_then(|config| config.subdomain.as_ref());
    
    if let Some(config) = tunnel_config.as_ref() {
        println!("[delete_tunnel] ✓ Tunnel config loaded");
        println!("[delete_tunnel]   - Name: {}", config.name);
        println!("[delete_tunnel]   - Credentials path: {:?}", config.credentials_path);
        println!("[delete_tunnel]   - Credentials file exists: {}", config.credentials_path.exists());
        println!("[delete_tunnel]   - Has token: {}", config.token.is_some());
        println!("[delete_tunnel]   - Hostname: {:?}", config.hostname);
    } else {
        println!("[delete_tunnel] ⚠ No local tunnel config found (tunnel may have been created externally)");
    }

    // Step 2: Create API client
    println!("[delete_tunnel] Step 2: Creating Cloudflare API client...");
    let client = match CloudflareClient::new(
        &creds.auth_method,
        creds.token.as_deref(),
        creds.email.as_deref(),
        creds.api_key.as_deref(),
    ) {
        Ok(client) => {
            println!("[delete_tunnel] ✓ API client created successfully");
            client
        }
        Err(e) => {
            eprintln!("[delete_tunnel] ✗ Failed to create API client: {}", e);
            return Err(format!("Failed to create API client: {}", e));
        }
    };

    // Step 3: Perform multi-stage cleanup
    println!("[delete_tunnel] Step 3: Performing multi-stage cleanup...");
    let cleanup_result = perform_multi_stage_cleanup(
        &tunnel_id,
        credentials_path,
        token,
        &account_id,
        &client,
    ).await;

    println!("[delete_tunnel] Cleanup result:");
    println!("[delete_tunnel]   - Success: {}", cleanup_result.success);
    println!("[delete_tunnel]   - Completed stage: {}", cleanup_result.completed_stage);
    println!("[delete_tunnel]   - Final status: {}", cleanup_result.final_status);
    println!("[delete_tunnel]   - Processes killed: {}", cleanup_result.processes_killed);
    println!("[delete_tunnel]   - Connections cleared: {}", cleanup_result.connections_cleared);
    if let Some(ref err) = cleanup_result.error_message {
        println!("[delete_tunnel]   - Error: {}", err);
    }

    // Step 4: Attempt deletion with retries
    const MAX_RETRIES: u32 = 5;
    const MAX_DELETION_TIME_SECS: u64 = 180; // 3 minutes total timeout
    let deletion_start_time = std::time::Instant::now();
    
    println!("[delete_tunnel] Step 4: Attempting to delete tunnel from Cloudflare API...");
    println!("[delete_tunnel]   Account ID: {}", account_id);
    println!("[delete_tunnel]   Tunnel ID: {}", tunnel_id);
    println!("[delete_tunnel]   Max retries: {}", MAX_RETRIES);
    println!("[delete_tunnel]   Max total time: {}s", MAX_DELETION_TIME_SECS);
    
    let mut retry_count = 0;
    let mut deletion_successful = false;
    
    loop {
        // Check timeout before each attempt
        let elapsed = deletion_start_time.elapsed().as_secs();
        if elapsed >= MAX_DELETION_TIME_SECS {
            let error_msg = format!("Deletion timeout after {}s. The tunnel may still have active connections. Please wait a few minutes and try again, or manually stop all cloudflared processes running this tunnel.", MAX_DELETION_TIME_SECS);
            eprintln!("[delete_tunnel] ===== {}", error_msg);
            return Err(error_msg);
        }
        
        let remaining_time = MAX_DELETION_TIME_SECS - elapsed;
        println!("[delete_tunnel]   Time elapsed: {}s, remaining: {}s", elapsed, remaining_time);
        retry_count += 1;
        println!("[delete_tunnel] Deletion attempt {}/{}...", retry_count, MAX_RETRIES);
        
        println!("[delete_tunnel]   Making DELETE request to Cloudflare API...");
        println!("[delete_tunnel]   Endpoint: /accounts/{}/cfd_tunnel/{}", account_id, tunnel_id);
        let delete_result = client.delete_tunnel(&account_id, &tunnel_id).await;
        
        match delete_result {
            Ok(_response) => {
                println!("[delete_tunnel] ✓ Successfully deleted tunnel {} from Cloudflare", tunnel_id);
                deletion_successful = true;
                break; // Success!
            }
            Err(ref error) => {
                let error_msg = error.to_string();
                println!("[delete_tunnel] ✗ Deletion attempt {} failed", retry_count);
                println!("[delete_tunnel]   Full error message: {}", error_msg);
                
                // Check if tunnel is already deleted (404)
                if error_msg.contains("404") || error_msg.contains("Not found") {
                    println!("[delete_tunnel]   Tunnel appears to be already deleted (404), treating as success");
                    deletion_successful = true;
                    break;
                }
                
                // Check for active connections error
                let is_active_connections_error = error_msg.contains("Error 1022") 
                    || error_msg.contains("active connections") 
                    || (error_msg.contains("1022") && error_msg.contains("Cannot delete tunnel"));
                
                if is_active_connections_error && retry_count < MAX_RETRIES {
                    println!("[delete_tunnel]   Detected Error 1022: Tunnel still has active connections");
                    println!("[delete_tunnel]   Waiting before retry...");
                    tokio::time::sleep(tokio::time::Duration::from_secs(10)).await;
                    continue;
                } else if retry_count >= MAX_RETRIES {
                    // Exhausted retries
                    let elapsed = deletion_start_time.elapsed().as_secs();
                    let mut final_error = format!("Failed to delete tunnel after {} attempt(s) ({}s elapsed).", retry_count, elapsed);
                    if is_active_connections_error {
                        final_error.push_str(" The tunnel still has active connections. Please wait a few minutes and try again, or manually stop all cloudflared processes running this tunnel.");
                    }
                    final_error.push_str(" Last error: ");
                    final_error.push_str(&error_msg);
                    return Err(final_error);
                } else {
                    // Non-retryable error
                    return Err(format!("Failed to delete tunnel: {}", error_msg));
                }
            }
        }
    }

    if !deletion_successful {
        return Err("Failed to delete tunnel".to_string());
    }

    // Step 5: Delete DNS record if it exists
    if let (Some(hostname), Some(subdomain)) = (hostname, subdomain) {
        println!("[delete_tunnel] Step 5: Attempting to delete DNS record...");
        println!("[delete_tunnel]   Hostname: {}", hostname);
        println!("[delete_tunnel]   Subdomain: {}", subdomain);
        
        // Try to find zone_id from domain
        if let Some(domain) = tunnel_config.as_ref().and_then(|c| c.domain.as_ref()) {
            match client.get_zones(&account_id).await {
                Ok(zones) => {
                    if let Some(zone) = zones.iter().find(|z| &z.name == domain) {
                        println!("[delete_tunnel]   Found zone: {} (ID: {})", zone.name, zone.id);
                        match client.delete_dns_record(&zone.id, subdomain, "CNAME").await {
                            Ok(_) => {
                                println!("[delete_tunnel] ✓ DNS record deleted successfully");
                            }
                            Err(e) => {
                                eprintln!("[delete_tunnel] ⚠ Warning: Failed to delete DNS record: {}", e);
                                eprintln!("[delete_tunnel] Tunnel was deleted, but DNS record may still exist");
                            }
                        }
                    } else {
                        println!("[delete_tunnel] ⚠ Zone '{}' not found, skipping DNS cleanup", domain);
                    }
                }
                Err(e) => {
                    eprintln!("[delete_tunnel] ⚠ Warning: Failed to get zones for DNS cleanup: {}", e);
                }
            }
        } else {
            println!("[delete_tunnel] ⚠ No domain in config, skipping DNS cleanup");
        }
    } else {
        println!("[delete_tunnel] Step 5: Skipping DNS cleanup (no hostname/subdomain)");
    }

    // Step 6: Delete local config
    println!("[delete_tunnel] Step 6: Deleting local tunnel configuration...");
    match delete_tunnel_config(&tunnel_id, &app) {
        Ok(_) => {
            println!("[delete_tunnel] ✓ Local config deleted successfully");
        }
        Err(e) => {
            eprintln!("[delete_tunnel] ⚠ Warning: Failed to delete local config: {}", e);
            eprintln!("[delete_tunnel] Tunnel was deleted from Cloudflare, but local config remains");
        }
    }

    println!("[delete_tunnel] ===== Tunnel deletion completed successfully =====");
    Ok(())
}

/**
 * Check if cloudflared is installed and get its path
 */
#[tauri::command]
pub fn check_cloudflared_command() -> CloudflaredInfo {
    check_cloudflared()
}

/**
 * Set token for an existing tunnel (for manually created tunnels)
 */
#[tauri::command]
pub async fn set_tunnel_token(
    app: AppHandle,
    tunnel_id: String,
    token: String,
) -> Result<(), String> {
    // Load existing config
    let mut tunnel_config = load_tunnel_config(&tunnel_id, &app)
        .map_err(|e| format!("Failed to load tunnel config: {}", e))?;
    
    // Update token
    tunnel_config.token = Some(token);
    
    // Save updated config
    save_tunnel_config(&tunnel_config, &app)
        .map_err(|e| format!("Failed to save tunnel config: {}", e))?;
    
    Ok(())
}

/**
 * Get tunnel metrics
 */
#[tauri::command]
pub async fn get_tunnel_metrics(
    creds: Credentials,
    account_id: String,
    tunnel_id: String,
    time_interval: Option<String>,
) -> Result<TunnelMetrics, String> {
    let client = CloudflareClient::new(
        &creds.auth_method,
        creds.token.as_deref(),
        creds.email.as_deref(),
        creds.api_key.as_deref(),
    ).map_err(|e| e.to_string())?;

    let interval = time_interval.as_deref().unwrap_or("24h");
    client.get_tunnel_metrics(&account_id, &tunnel_id, interval)
        .await.map_err(|e| e.to_string())
}

/**
 * Get zone/domain metrics
 */
#[tauri::command]
pub async fn get_zone_metrics(
    creds: Credentials,
    zone_id: String,
    time_interval: Option<String>,
) -> Result<ZoneMetrics, String> {
    let client = CloudflareClient::new(
        &creds.auth_method,
        creds.token.as_deref(),
        creds.email.as_deref(),
        creds.api_key.as_deref(),
    ).map_err(|e| e.to_string())?;

    let interval = time_interval.as_deref().unwrap_or("24h");
    client.get_zone_metrics(&zone_id, interval)
        .await.map_err(|e| e.to_string())
}

