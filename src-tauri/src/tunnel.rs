use std::collections::HashMap;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, LazyLock};
use serde::{Deserialize, Serialize};
use tauri::AppHandle;

// Configuration constants for multi-stage cleanup
const STAGE_1_WAIT_MS: u64 = 5000; // Wait after process termination
const STAGE_2_WAIT_MS: u64 = 10000; // Wait after CLI cleanup
const STAGE_3_MAX_POLL_TIME_MS: u64 = 60000; // Maximum time to poll for status change
const STAGE_3_POLL_INTERVAL_MS: u64 = 5000; // Interval between status checks
const STAGE_4_WAIT_MS: u64 = 10000; // Wait after aggressive cleanup
const STAGE_5_MAX_WAIT_MS: u64 = 90000; // Maximum extended wait time
const STAGE_5_POLL_INTERVAL_MS: u64 = 10000; // Interval during extended wait

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TunnelConfig {
    pub tunnel_id: String,
    pub name: String,
    pub account_id: String,
    pub local_host: String,
    pub local_port: u16,
    pub domain: Option<String>,
    pub subdomain: Option<String>,
    pub hostname: Option<String>,
    pub credentials_path: PathBuf,
    #[serde(default)]
    pub token: Option<String>, // Token for remotely managed tunnels
}

static RUNNING_TUNNELS: LazyLock<Mutex<HashMap<String, Child>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/**
 * Helper function to lock RUNNING_TUNNELS mutex with poison recovery
 * If the mutex is poisoned (another thread panicked while holding the lock),
 * we recover by extracting the inner value and continuing
 */
fn lock_tunnels() -> std::sync::MutexGuard<'static, HashMap<String, Child>> {
    RUNNING_TUNNELS.lock().unwrap_or_else(|poisoned| {
        eprintln!("[WARNING] Mutex poisoned, recovering state...");
        poisoned.into_inner()
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudflaredInfo {
    pub installed: bool,
    pub path: Option<String>,
}

/**
 * Check if cloudflared is installed and get its path
 */
pub fn check_cloudflared() -> CloudflaredInfo {
    // Try to find the path using which/where command
    let path = if cfg!(target_os = "windows") {
        Command::new("where")
            .arg("cloudflared")
            .output()
            .ok()
            .and_then(|output| {
                if output.status.success() {
                    String::from_utf8(output.stdout).ok()
                        .and_then(|s| s.lines().next().map(|line| line.trim().to_string()))
                } else {
                    None
                }
            })
    } else {
        Command::new("which")
            .arg("cloudflared")
            .output()
            .ok()
            .and_then(|output| {
                if output.status.success() {
                    String::from_utf8(output.stdout).ok()
                        .and_then(|s| s.lines().next().map(|line| line.trim().to_string()))
                } else {
                    None
                }
            })
    };

    // Verify it's actually executable
    let installed = if let Some(ref path_str) = path {
        Command::new(path_str)
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok()
    } else {
        // Fallback to checking if command exists in PATH
        Command::new("cloudflared")
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok()
    };

    CloudflaredInfo {
        installed,
        path: if installed { path } else { None },
    }
}

/**
 * Create a tunnel using cloudflared CLI
 * This generates the credentials file automatically
 * Note: cloudflared must be authenticated first (via cloudflared login)
 */
pub fn create_tunnel_with_cli(
    tunnel_name: &str,
    _account_id: &str,
    credentials_path: &PathBuf,
) -> anyhow::Result<String> {
    if !check_cloudflared().installed {
        return Err(anyhow::anyhow!("cloudflared is not installed"));
    }

    // Ensure the directory exists
    if let Some(parent) = credentials_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let credentials_path_str = credentials_path.to_str()
        .ok_or_else(|| anyhow::anyhow!("Invalid credentials path"))?;

    // Use cloudflared CLI to create the tunnel
    // This will create the tunnel in Cloudflare and generate the credentials file
    // Format: cloudflared tunnel create <name> --credentials-file <path>
    let output = Command::new("cloudflared")
        .arg("tunnel")
        .arg("create")
        .arg(tunnel_name)
        .arg("--credentials-file")
        .arg(credentials_path_str)
        .output()?;

    if !output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let error_msg = if !stderr.is_empty() {
            format!("{}\n{}", stdout, stderr)
        } else {
            stdout.to_string()
        };
        return Err(anyhow::anyhow!("Failed to create tunnel: {}", error_msg));
    }

    // The credentials file contains the tunnel ID
    // Read it to extract the tunnel ID
    if credentials_path.exists() {
        let creds_content = std::fs::read_to_string(credentials_path)?;
        let creds_json: serde_json::Value = serde_json::from_str(&creds_content)
            .map_err(|e| anyhow::anyhow!("Failed to parse credentials file: {}", e))?;
        
        if let Some(tunnel_id) = creds_json.get("TunnelID").and_then(|v| v.as_str()) {
            return Ok(tunnel_id.to_string());
        }
        
        // Try alternative field names
        if let Some(tunnel_id) = creds_json.get("tunnel_id").and_then(|v| v.as_str()) {
            return Ok(tunnel_id.to_string());
        }
    }

    // Fallback: try to extract from output
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let combined_output = format!("{}\n{}", stdout, stderr);

    // Look for tunnel ID in output (usually UUID format)
    for line in combined_output.lines() {
        // Look for patterns like "Created tunnel <id>" or "tunnel ID: <id>"
        if line.contains("Created tunnel") || line.contains("tunnel ID") || line.contains("Tunnel ID") {
            // Try to extract UUID (format: xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx)
            let parts: Vec<&str> = line.split_whitespace().collect();
            for part in parts {
                // Check if it looks like a UUID
                if part.len() == 36 && part.matches('-').count() == 4 {
                    return Ok(part.to_string());
                }
            }
        }
    }

    Err(anyhow::anyhow!(
        "Failed to extract tunnel ID. Please check that cloudflared is authenticated (run 'cloudflared login') and the credentials file was created successfully."
    ))
}

/**
 * Create tunnel config file with ingress rules
 */
pub fn create_tunnel_config_file(
    config_path: &PathBuf,
    local_host: &str,
    local_port: u16,
) -> anyhow::Result<()> {
    // Ensure the directory exists
    if let Some(parent) = config_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    // Create the config YAML
    let config_content = format!(
        r#"tunnel: <TUNNEL_ID>
credentials-file: <CREDENTIALS_FILE>

ingress:
  - hostname: <HOSTNAME>
    service: http://{}:{}
  - service: http_status:404
"#,
        local_host, local_port
    );

    std::fs::write(config_path, config_content)?;
    Ok(())
}

/**
 * Start a tunnel process
 * Supports both token-based (remotely managed) and credentials file-based (locally managed) tunnels
 */
pub fn start_tunnel(config: &TunnelConfig) -> anyhow::Result<()> {
    let mut tunnels = lock_tunnels();
    
    if tunnels.contains_key(&config.tunnel_id) {
        return Err(anyhow::anyhow!("Tunnel is already running"));
    }

    if !check_cloudflared().installed {
        return Err(anyhow::anyhow!("cloudflared is not installed"));
    }

    // Build the command
    let mut cmd = Command::new("cloudflared");
    cmd.arg("tunnel")
        .arg("run")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    // Use token if available (remotely managed tunnel)
    if let Some(ref token) = config.token {
        cmd.arg("--token").arg(token);
    } else {
        // Use credentials file (locally managed tunnel)
        let credentials_path = config.credentials_path.to_str()
            .ok_or_else(|| anyhow::anyhow!("Invalid credentials path"))?;

        // Check if credentials file exists
        if !config.credentials_path.exists() {
            return Err(anyhow::anyhow!("Credentials file not found at: {}. Either provide a token or ensure credentials file exists.", credentials_path));
        }

        cmd.arg("--credentials-file")
            .arg(credentials_path)
            .arg(&config.tunnel_id);
    }

    let child = cmd.spawn()?;

    tunnels.insert(config.tunnel_id.clone(), child);
    Ok(())
}

/**
 * Stop a tunnel process
 */
pub fn stop_tunnel(tunnel_id: &str) -> anyhow::Result<()> {
    let mut tunnels = lock_tunnels();
    
    if let Some(mut child) = tunnels.remove(tunnel_id) {
        // Try graceful kill first
        let _ = child.kill();
        // Wait for it to terminate (with timeout)
        let _ = child.wait();
    }
    Ok(())
}

/**
 * Forcefully kill any cloudflared processes running a specific tunnel
 * This is a more aggressive approach that finds and kills processes by tunnel ID or token
 */
pub fn force_kill_tunnel_processes(tunnel_id: &str) -> anyhow::Result<()> {
    force_kill_tunnel_processes_with_token(tunnel_id, None)
}

/**
 * Forcefully kill any cloudflared processes running a specific tunnel
 * Can search by tunnel ID or by token (for remotely managed tunnels)
 */
pub fn force_kill_tunnel_processes_with_token(tunnel_id: &str, token: Option<&str>) -> anyhow::Result<()> {
    println!("[force_kill_tunnel] ===== Force-killing processes for tunnel: {} =====", tunnel_id);
    if let Some(t) = token {
        println!("[force_kill_tunnel] Also searching by token (length: {})", t.len());
    }
    
    if !check_cloudflared().installed {
        println!("[force_kill_tunnel] cloudflared is not installed, nothing to kill");
        return Ok(()); // If cloudflared isn't installed, nothing to kill
    }
    println!("[force_kill_tunnel] cloudflared is installed");

    let mut killed_any = false;

    #[cfg(target_os = "windows")]
    {
        // On Windows, use wmic to find processes with the tunnel ID in command line
        // Then kill those specific processes
        let wmic_output = Command::new("wmic")
            .arg("process")
            .arg("where")
            .arg(format!("name='cloudflared.exe' and CommandLine like '%{}%'", tunnel_id))
            .arg("get")
            .arg("ProcessId")
            .arg("/format:value")
            .output();
        
        if let Ok(output) = wmic_output {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                if line.starts_with("ProcessId=") {
                    if let Some(pid) = line.strip_prefix("ProcessId=") {
                        let pid = pid.trim();
                        if !pid.is_empty() {
                            println!("[force_kill_tunnel] Killing process {} for tunnel {} on Windows", pid, tunnel_id);
                            let _ = Command::new("taskkill")
                                .arg("/F")
                                .arg("/PID")
                                .arg(pid)
                                .arg("/T")
                                .output();
                        }
                    }
                }
            }
        }
        
        // Fallback: try to kill processes with tunnel ID in command line using PowerShell
        let _ = Command::new("powershell")
            .arg("-Command")
            .arg(format!("Get-Process cloudflared -ErrorAction SilentlyContinue | Where-Object {{ $_.CommandLine -like '*{}*' }} | Stop-Process -Force", tunnel_id))
            .output();

        // If we have a token, also search for processes running with that token on Windows
        if let Some(tunnel_token) = token {
            let token_search = if tunnel_token.len() > 20 {
                &tunnel_token[..20]
            } else {
                tunnel_token
            };
            
            println!("[force_kill_tunnel] Searching for token-based processes on Windows...");
            let _ = Command::new("powershell")
                .arg("-Command")
                .arg(format!("Get-Process cloudflared -ErrorAction SilentlyContinue | Where-Object {{ $_.CommandLine -like '*--token*{}*' }} | Stop-Process -Force", token_search))
                .output();
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        println!("[force_kill_tunnel] Using Unix-style process killing (macOS/Linux)");
        
        // On Unix-like systems (macOS, Linux), use pgrep and pkill
        // First, try to find processes with the tunnel ID
        let pattern = format!("cloudflared.*tunnel.*run.*{}", tunnel_id);
        println!("[force_kill_tunnel] Searching for processes matching pattern: {}", pattern);
        
        let pgrep_output = Command::new("pgrep")
            .arg("-f")
            .arg(&pattern)
            .output();
        
        match pgrep_output {
            Ok(output) => {
                if output.status.success() {
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    let pids: Vec<&str> = stdout
                        .lines()
                        .filter_map(|line| {
                            let pid = line.trim();
                            if !pid.is_empty() { Some(pid) } else { None }
                        })
                        .collect();
                    
                    if pids.is_empty() {
                        println!("[force_kill_tunnel] No processes found matching pattern: {}", pattern);
                    } else {
                        println!("[force_kill_tunnel] Found {} process(es) matching pattern", pids.len());
                        for pid in &pids {
                            println!("[force_kill_tunnel]   - PID: {}", pid);
                        }
                        
                        for pid in pids {
                            println!("[force_kill_tunnel] Killing process {} for tunnel {}", pid, tunnel_id);
                            let kill_result = Command::new("kill")
                                .arg("-9")
                                .arg(pid)
                                .output();
                            
                            match kill_result {
                                Ok(kill_output) => {
                                    if kill_output.status.success() {
                                        println!("[force_kill_tunnel]   ✓ Successfully killed PID {}", pid);
                                    } else {
                                        let stderr = String::from_utf8_lossy(&kill_output.stderr);
                                        eprintln!("[force_kill_tunnel]   ✗ Failed to kill PID {}: {}", pid, stderr.trim());
                                    }
                                }
                                Err(e) => {
                                    eprintln!("[force_kill_tunnel]   ✗ Error killing PID {}: {}", pid, e);
                                }
                            }
                        }
                    }
                } else {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    println!("[force_kill_tunnel] pgrep found no processes (exit code: {:?}, stderr: {})", 
                        output.status.code(), stderr.trim());
                }
            }
            Err(e) => {
                eprintln!("[force_kill_tunnel] ✗ Error running pgrep: {}", e);
            }
        }
        
        // Also try to kill any cloudflared processes that might be running this tunnel
        // This is a fallback if the specific pattern doesn't match
        let fallback_pattern = format!("cloudflared.*{}", tunnel_id);
        println!("[force_kill_tunnel] Trying fallback pattern: {}", fallback_pattern);
        let pkill_result = Command::new("pkill")
            .arg("-9")
            .arg("-f")
            .arg(&fallback_pattern)
            .output();
        
        match pkill_result {
            Ok(output) => {
                if output.status.success() {
                    println!("[force_kill_tunnel] ✓ pkill succeeded with fallback pattern");
                    killed_any = true;
                } else {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    println!("[force_kill_tunnel] pkill found no processes (exit code: {:?}, stderr: {})", 
                        output.status.code(), stderr.trim());
                }
            }
            Err(e) => {
                eprintln!("[force_kill_tunnel] ✗ Error running pkill: {}", e);
            }
        }

        // If we have a token, also search for processes running with that token
        // This is important for remotely managed tunnels where the tunnel ID might not be in the command line
        if let Some(tunnel_token) = token {
            println!("[force_kill_tunnel] Searching for processes with token...");
            // Extract a unique portion of the token to search for (first 30 chars should be unique enough)
            // Use a longer prefix to avoid false matches
            let token_search = if tunnel_token.len() > 30 {
                &tunnel_token[..30]
            } else {
                tunnel_token
            };
            
            // Try multiple patterns - token might appear as --token <token> or --token=<token>
            let patterns = vec![
                format!("cloudflared.*tunnel.*run.*--token.*{}", token_search),
                format!("cloudflared.*--token.*{}", token_search),
                format!("--token.*{}", token_search),
            ];
            
            for token_pattern in patterns {
                println!("[force_kill_tunnel] Searching for token-based processes with pattern: {}...", 
                    if token_pattern.len() > 80 { format!("{}...", &token_pattern[..80]) } else { token_pattern.clone() });
                
                let pgrep_token_output = Command::new("pgrep")
                    .arg("-f")
                    .arg(&token_pattern)
                    .output();
            
                match pgrep_token_output {
                    Ok(output) => {
                        if output.status.success() {
                            let stdout = String::from_utf8_lossy(&output.stdout);
                            let pids: Vec<&str> = stdout
                                .lines()
                                .filter_map(|line| {
                                    let pid = line.trim();
                                    if !pid.is_empty() { Some(pid) } else { None }
                                })
                                .collect();
                            
                            if !pids.is_empty() {
                                println!("[force_kill_tunnel] Found {} token-based process(es) with pattern", pids.len());
                                for pid in &pids {
                                    println!("[force_kill_tunnel]   - PID: {}", pid);
                                }
                                
                                for pid in pids {
                                    println!("[force_kill_tunnel] Killing token-based process {}", pid);
                                    let kill_result = Command::new("kill")
                                        .arg("-9")
                                        .arg(pid)
                                        .output();
                                    
                                    match kill_result {
                                        Ok(kill_output) => {
                                            if kill_output.status.success() {
                                                println!("[force_kill_tunnel]   ✓ Successfully killed PID {}", pid);
                                                killed_any = true;
                                            } else {
                                                let stderr = String::from_utf8_lossy(&kill_output.stderr);
                                                eprintln!("[force_kill_tunnel]   ✗ Failed to kill PID {}: {}", pid, stderr.trim());
                                            }
                                        }
                                        Err(e) => {
                                            eprintln!("[force_kill_tunnel]   ✗ Error killing PID {}: {}", pid, e);
                                        }
                                    }
                                }
                                break; // Found and killed processes, no need to try other patterns
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("[force_kill_tunnel] ✗ Error searching for token-based processes with pattern: {}", e);
                    }
                }
            }
        }
    }

    if killed_any {
        println!("[force_kill_tunnel] ===== Force-kill completed (some processes were killed) =====");
    } else {
        println!("[force_kill_tunnel] ===== Force-kill completed (no processes found) =====");
    }
    Ok(())
}

/**
 * Check if a tunnel is running
 */
pub fn is_tunnel_running(tunnel_id: &str) -> bool {
    let mut tunnels = lock_tunnels();
    
    if let Some(child) = tunnels.get_mut(tunnel_id) {
        match child.try_wait() {
            Ok(Some(_)) => {
                tunnels.remove(tunnel_id);
                false
            }
            Ok(None) => true,
            Err(_) => {
                tunnels.remove(tunnel_id);
                false
            }
        }
    } else {
        false
    }
}

/**
 * Get all running tunnel IDs
 */
pub fn get_running_tunnels() -> Vec<String> {
    let tunnels = lock_tunnels();
    tunnels.keys().cloned().collect()
}

/**
 * Stop all running tunnels
 */
pub fn stop_all_tunnels() -> anyhow::Result<()> {
    let tunnel_ids: Vec<String> = {
        let tunnels = lock_tunnels();
        tunnels.keys().cloned().collect()
    };
    
    for tunnel_id in tunnel_ids {
        stop_tunnel(&tunnel_id)?;
    }
    Ok(())
}

/**
 * Save tunnel config to file
 */
pub fn save_tunnel_config(config: &TunnelConfig, app: &AppHandle) -> anyhow::Result<PathBuf> {
    use crate::utils::get_tunnels_dir;
    
    let tunnels_dir = get_tunnels_dir(app)?;
    let config_path = tunnels_dir.join(format!("{}.json", config.tunnel_id));
    
    let json = serde_json::to_string_pretty(config)?;
    std::fs::write(&config_path, json)?;
    
    Ok(config_path)
}

/**
 * Load tunnel config from file
 */
pub fn load_tunnel_config(tunnel_id: &str, app: &AppHandle) -> anyhow::Result<TunnelConfig> {
    use crate::utils::get_tunnels_dir;
    
    let tunnels_dir = get_tunnels_dir(app)?;
    let config_path = tunnels_dir.join(format!("{}.json", tunnel_id));
    
    let json = std::fs::read_to_string(&config_path)?;
    let config: TunnelConfig = serde_json::from_str(&json)?;
    
    Ok(config)
}

/**
 * List all saved tunnel configs
 */
pub fn list_tunnel_configs(app: &AppHandle) -> anyhow::Result<Vec<TunnelConfig>> {
    use crate::utils::get_tunnels_dir;
    
    let tunnels_dir = get_tunnels_dir(app)?;
    let mut configs = Vec::new();
    
    if tunnels_dir.exists() {
        for entry in std::fs::read_dir(&tunnels_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("json") {
                if let Ok(json) = std::fs::read_to_string(&path) {
                    if let Ok(config) = serde_json::from_str::<TunnelConfig>(&json) {
                        configs.push(config);
                    }
                }
            }
        }
    }
    
    Ok(configs)
}

/**
 * Delete tunnel config file
 */
pub fn delete_tunnel_config(tunnel_id: &str, app: &AppHandle) -> anyhow::Result<()> {
    use crate::utils::get_tunnels_dir;
    
    let tunnels_dir = get_tunnels_dir(app)?;
    let config_path = tunnels_dir.join(format!("{}.json", tunnel_id));
    
    if config_path.exists() {
        std::fs::remove_file(&config_path)?;
    }
    
    Ok(())
}

/**
 * Cleanup stale connections for a specific tunnel
 * Runs: cloudflared tunnel cleanup <tunnel_id> [--credentials-file <path>]
 * For locally managed tunnels, credentials file is required
 * For remotely managed tunnels (token-based), credentials file is optional
 * 
 * Returns Ok(()) if cleanup succeeds, or Err with a message if it fails.
 * This function tries multiple approaches to cleanup connections.
 */
pub fn cleanup_tunnel_connections(tunnel_id: &str, credentials_path: Option<&PathBuf>, token: Option<&str>) -> anyhow::Result<()> {
    println!("[cleanup_tunnel] ===== Starting cleanup for tunnel: {} =====", tunnel_id);
    println!("[cleanup_tunnel] Input parameters:");
    println!("[cleanup_tunnel]   - Tunnel ID: {}", tunnel_id);
    println!("[cleanup_tunnel]   - Credentials path: {:?}", credentials_path.map(|p| p.to_string_lossy().to_string()));
    println!("[cleanup_tunnel]   - Has token: {}", token.is_some());
    if let Some(t) = token {
        println!("[cleanup_tunnel]   - Token length: {} chars", t.len());
        println!("[cleanup_tunnel]   - Token preview: {}...", if t.len() > 20 { &t[..20] } else { "***" });
    }
    
    if !check_cloudflared().installed {
        eprintln!("[cleanup_tunnel] ✗ cloudflared is not installed");
        return Err(anyhow::anyhow!("cloudflared is not installed"));
    }
    println!("[cleanup_tunnel] ✓ cloudflared is installed");

    // Try cleanup with credentials file first (for locally managed tunnels)
    if let Some(creds_path) = credentials_path {
        if creds_path.exists() {
            let credentials_path_str = creds_path.to_str()
                .ok_or_else(|| anyhow::anyhow!("Invalid credentials path"))?;
            
            println!("[cleanup_tunnel] Attempt 1: Trying cleanup with credentials file...");
            println!("[cleanup_tunnel]   Credentials path: {}", credentials_path_str);
            
            let mut cmd = Command::new("cloudflared");
            cmd.arg("tunnel")
                .arg("cleanup")
                .arg(tunnel_id)
                .arg("--credentials-file")
                .arg(credentials_path_str);

            println!("[cleanup_tunnel]   Command: cloudflared tunnel cleanup {} --credentials-file {}", tunnel_id, credentials_path_str);
            let output = cmd.output()?;
            
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            
            println!("[cleanup_tunnel]   Exit code: {}", output.status.code().unwrap_or(-1));
            if !stdout.trim().is_empty() {
                println!("[cleanup_tunnel]   stdout: {}", stdout.trim());
            }
            if !stderr.trim().is_empty() {
                println!("[cleanup_tunnel]   stderr: {}", stderr.trim());
            }
            
            if output.status.success() {
                println!("[cleanup_tunnel] ✓ Cleanup with credentials file succeeded");
                println!("[cleanup_tunnel]   Full output:");
                if !stdout.trim().is_empty() {
                    println!("[cleanup_tunnel]     stdout: {}", stdout.trim());
                }
                if !stderr.trim().is_empty() {
                    println!("[cleanup_tunnel]     stderr: {}", stderr.trim());
                }
                return Ok(());
            }
            
            // Log detailed failure information
            println!("[cleanup_tunnel] ✗ Cleanup with credentials file failed");
            println!("[cleanup_tunnel]   Exit code: {:?}", output.status.code());
            println!("[cleanup_tunnel]   Full stdout: {}", stdout.trim());
            println!("[cleanup_tunnel]   Full stderr: {}", stderr.trim());
            
            // Check for specific error patterns
            let stderr_lower = stderr.to_lowercase();
            let stdout_lower = stdout.to_lowercase();
            
            if stderr_lower.contains("origin cert") || stderr_lower.contains("origincert") || 
               stdout_lower.contains("origin cert") || stdout_lower.contains("origincert") {
                println!("[cleanup_tunnel]   ⚠ Origin cert error detected in output");
                println!("[cleanup_tunnel]   This is expected for remotely managed tunnels, trying alternative methods...");
            } else if stderr_lower.contains("not found") || stdout_lower.contains("not found") {
                println!("[cleanup_tunnel]   ⚠ Tunnel not found error - tunnel may already be deleted");
            } else if stderr_lower.contains("permission") || stderr_lower.contains("unauthorized") {
                println!("[cleanup_tunnel]   ⚠ Permission error - credentials may be invalid");
            } else {
                // If it failed but not due to origin cert, return the error
                let error_msg = if !stderr.is_empty() {
                    format!("{}\n{}", stdout, stderr)
                } else {
                    stdout.to_string()
                };
                eprintln!("[cleanup_tunnel] ✗ Cleanup with credentials file failed with unexpected error");
                return Err(anyhow::anyhow!("Failed to cleanup tunnel connections: {}", error_msg));
            }
            // If it's an origin cert error, fall through to try without credentials
        } else {
            println!("[cleanup_tunnel]   ⚠ Credentials file does not exist: {:?}", creds_path);
        }
    } else {
        println!("[cleanup_tunnel]   No credentials path provided");
    }

    // Try cleanup with token (for remotely managed tunnels)
    if let Some(tunnel_token) = token {
        println!("[cleanup_tunnel] Attempt 2: Trying cleanup with token...");
        println!("[cleanup_tunnel]   Token present: {} (length: {})", 
            if tunnel_token.len() > 20 { format!("{}...", &tunnel_token[..20]) } else { "***".to_string() },
            tunnel_token.len());
        
        let mut cmd = Command::new("cloudflared");
        cmd.arg("tunnel")
            .arg("cleanup")
            .arg(tunnel_id)
            .arg("--token")
            .arg(tunnel_token);

        println!("[cleanup_tunnel]   Command: cloudflared tunnel cleanup {} --token <token>", tunnel_id);
        let output = cmd.output()?;
        
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        
        println!("[cleanup_tunnel]   Exit code: {}", output.status.code().unwrap_or(-1));
        if !stdout.trim().is_empty() {
            println!("[cleanup_tunnel]   stdout: {}", stdout.trim());
        }
        if !stderr.trim().is_empty() {
            println!("[cleanup_tunnel]   stderr: {}", stderr.trim());
        }
        
        if output.status.success() {
            println!("[cleanup_tunnel] ✓ Cleanup with token succeeded");
            println!("[cleanup_tunnel]   Full output:");
            if !stdout.trim().is_empty() {
                println!("[cleanup_tunnel]     stdout: {}", stdout.trim());
            }
            if !stderr.trim().is_empty() {
                println!("[cleanup_tunnel]     stderr: {}", stderr.trim());
            }
            return Ok(());
        }
        
        // Log detailed failure information
        println!("[cleanup_tunnel] ✗ Cleanup with token failed");
        println!("[cleanup_tunnel]   Exit code: {:?}", output.status.code());
        println!("[cleanup_tunnel]   Full stdout: {}", stdout.trim());
        println!("[cleanup_tunnel]   Full stderr: {}", stderr.trim());
        
        // Check for specific error patterns
        let stderr_lower = stderr.to_lowercase();
        let stdout_lower = stdout.to_lowercase();
        
        if stderr_lower.contains("invalid token") || stdout_lower.contains("invalid token") {
            println!("[cleanup_tunnel]   ⚠ Invalid token error - token may be expired or invalid");
        } else if stderr_lower.contains("not found") || stdout_lower.contains("not found") {
            println!("[cleanup_tunnel]   ⚠ Tunnel not found error - tunnel may already be deleted");
        } else if stderr_lower.contains("permission") || stderr_lower.contains("unauthorized") {
            println!("[cleanup_tunnel]   ⚠ Permission error - token may not have required permissions");
        }
        
        // If token-based cleanup fails, fall through to try without any auth
        println!("[cleanup_tunnel]   ⚠ Cleanup with token failed, trying without authentication...");
    } else {
        println!("[cleanup_tunnel]   No token provided");
    }

    // Last resort: try cleanup without credentials (might work if tunnel is already stopped)
    println!("[cleanup_tunnel] Attempt 3: Trying cleanup without authentication (last resort)...");
    let mut cmd = Command::new("cloudflared");
    cmd.arg("tunnel")
        .arg("cleanup")
        .arg(tunnel_id);

    println!("[cleanup_tunnel]   Command: cloudflared tunnel cleanup {}", tunnel_id);
    let output = cmd.output()?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    
    println!("[cleanup_tunnel]   Exit code: {}", output.status.code().unwrap_or(-1));
    if !stdout.trim().is_empty() {
        println!("[cleanup_tunnel]   stdout: {}", stdout.trim());
    }
    if !stderr.trim().is_empty() {
        println!("[cleanup_tunnel]   stderr: {}", stderr.trim());
    }

    if !output.status.success() {
        let error_msg = if !stderr.is_empty() {
            format!("{}\n{}", stdout, stderr)
        } else {
            stdout.to_string()
        };
        
        println!("[cleanup_tunnel] ✗ Cleanup without authentication failed");
        println!("[cleanup_tunnel]   Exit code: {:?}", output.status.code());
        println!("[cleanup_tunnel]   Full stdout: {}", stdout.trim());
        println!("[cleanup_tunnel]   Full stderr: {}", stderr.trim());
        
        // Check for specific error patterns
        let error_lower = error_msg.to_lowercase();
        
        if error_lower.contains("origin cert") || error_lower.contains("origincert") {
            // Return a specific error that indicates cleanup was skipped (not failed)
            // This allows deletion logic to handle it specially (skip cleanup retries, wait longer)
            println!("[cleanup_tunnel]   ⚠ Origin cert error detected - cleanup skipped for remotely managed tunnel");
            println!("[cleanup_tunnel]   Connections will clear naturally after tunnel stops");
            return Err(anyhow::anyhow!("CLEANUP_SKIPPED: Origin certificate required but not available. This is expected for remotely managed (token-based) tunnels. Connections will clear naturally."));
        } else if error_lower.contains("not found") {
            println!("[cleanup_tunnel]   ⚠ Tunnel not found - may already be deleted or doesn't exist");
            println!("[cleanup_tunnel]   Returning success as tunnel cleanup is not needed");
            return Ok(()); // If tunnel doesn't exist, cleanup is not needed
        } else if error_lower.contains("no connections") || error_lower.contains("no active connections") {
            println!("[cleanup_tunnel]   ✓ No active connections found - cleanup not needed");
            return Ok(()); // No connections to clean up
        }
        
        eprintln!("[cleanup_tunnel] ✗ All cleanup attempts failed");
        eprintln!("[cleanup_tunnel]   Final error: {}", error_msg);
        return Err(anyhow::anyhow!("Failed to cleanup tunnel connections: {}", error_msg));
    }

    println!("[cleanup_tunnel] ✓ Cleanup without authentication succeeded");
    println!("[cleanup_tunnel]   Full output:");
    if !stdout.trim().is_empty() {
        println!("[cleanup_tunnel]     stdout: {}", stdout.trim());
    }
    if !stderr.trim().is_empty() {
        println!("[cleanup_tunnel]     stderr: {}", stderr.trim());
    }
    println!("[cleanup_tunnel] ===== Cleanup completed successfully =====");
    Ok(())
}

/**
 * Cleanup result structure for multi-stage cleanup
 */
#[derive(Debug, Clone)]
pub struct CleanupResult {
    pub success: bool,
    pub completed_stage: u8,
    pub final_status: String,
    pub processes_killed: u32,
    pub connections_cleared: bool,
    pub error_message: Option<String>,
}

/**
 * Find all cloudflared processes (not just tunnel-specific)
 */
pub fn find_all_cloudflared_processes() -> Vec<String> {
    let mut pids = Vec::new();
    
    if !check_cloudflared().installed {
        return pids;
    }

    #[cfg(target_os = "windows")]
    {
        // On Windows, use wmic to find all cloudflared processes
        if let Ok(output) = Command::new("wmic")
            .arg("process")
            .arg("where")
            .arg("name='cloudflared.exe'")
            .arg("get")
            .arg("ProcessId")
            .arg("/format:value")
            .output()
        {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                if line.starts_with("ProcessId=") {
                    if let Some(pid) = line.strip_prefix("ProcessId=") {
                        let pid = pid.trim();
                        if !pid.is_empty() {
                            pids.push(pid.to_string());
                        }
                    }
                }
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        // On Unix-like systems, use pgrep
        if let Ok(output) = Command::new("pgrep")
            .arg("-f")
            .arg("cloudflared")
            .output()
        {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                for line in stdout.lines() {
                    let pid = line.trim();
                    if !pid.is_empty() {
                        pids.push(pid.to_string());
                    }
                }
            }
        }
    }

    pids
}

/**
 * Kill all cloudflared processes system-wide (nuclear option)
 */
pub fn kill_all_cloudflared_processes() -> anyhow::Result<u32> {
    println!("[kill_all_cloudflared] ===== Killing ALL cloudflared processes =====");
    
    if !check_cloudflared().installed {
        println!("[kill_all_cloudflared] cloudflared is not installed, nothing to kill");
        return Ok(0);
    }

    let mut killed_count = 0;

    #[cfg(target_os = "windows")]
    {
        // On Windows, use taskkill to kill all cloudflared processes
        if let Ok(output) = Command::new("taskkill")
            .arg("/F")
            .arg("/IM")
            .arg("cloudflared.exe")
            .arg("/T")
            .output()
        {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                // Count how many processes were killed
                for line in stdout.lines() {
                    if line.contains("terminated") || line.contains("PID") {
                        killed_count += 1;
                    }
                }
                println!("[kill_all_cloudflared] ✓ Killed all cloudflared processes on Windows");
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        // On Unix-like systems, use pkill
        if let Ok(output) = Command::new("pkill")
            .arg("-9")
            .arg("-f")
            .arg("cloudflared")
            .output()
        {
            if output.status.success() {
                // pkill doesn't tell us how many, so we'll estimate
                killed_count = 1; // At least one was killed
                println!("[kill_all_cloudflared] ✓ Killed all cloudflared processes");
            } else {
                // Check if no processes were found (exit code 1)
                if output.status.code() == Some(1) {
                    println!("[kill_all_cloudflared] No cloudflared processes found");
                }
            }
        }
    }

    println!("[kill_all_cloudflared] ===== Kill all completed (killed: {}) =====", killed_count);
    Ok(killed_count)
}

/**
 * Verify no processes are running for a specific tunnel
 * Can also check by token for remotely managed tunnels
 */
pub fn verify_no_processes_running(tunnel_id: &str) -> bool {
    verify_no_processes_running_with_token(tunnel_id, None)
}

/**
 * Verify no processes are running for a specific tunnel
 * Can check by tunnel ID or by token
 */
pub fn verify_no_processes_running_with_token(tunnel_id: &str, token: Option<&str>) -> bool {
    // Check tracked processes first
    if is_tunnel_running(tunnel_id) {
        return false;
    }

    // Check for any processes with this tunnel ID
    #[cfg(target_os = "windows")]
    {
        if let Ok(output) = Command::new("wmic")
            .arg("process")
            .arg("where")
            .arg(format!("name='cloudflared.exe' and CommandLine like '%{}%'", tunnel_id))
            .arg("get")
            .arg("ProcessId")
            .arg("/format:value")
            .output()
        {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                if line.starts_with("ProcessId=") {
                    if let Some(pid) = line.strip_prefix("ProcessId=") {
                        if !pid.trim().is_empty() {
                            return false; // Found a process
                        }
                    }
                }
            }
        }

        // Also check for token-based processes on Windows if token is provided
        if let Some(tunnel_token) = token {
            let token_search = if tunnel_token.len() > 20 {
                &tunnel_token[..20]
            } else {
                tunnel_token
            };
            
            if let Ok(output) = Command::new("wmic")
                .arg("process")
                .arg("where")
                .arg(format!("name='cloudflared.exe' and CommandLine like '%--token%{}%'", token_search))
                .arg("get")
                .arg("ProcessId")
                .arg("/format:value")
                .output()
            {
                let stdout = String::from_utf8_lossy(&output.stdout);
                for line in stdout.lines() {
                    if line.starts_with("ProcessId=") {
                        if let Some(pid) = line.strip_prefix("ProcessId=") {
                            if !pid.trim().is_empty() {
                                return false; // Found a token-based process
                            }
                        }
                    }
                }
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        let pattern = format!("cloudflared.*{}", tunnel_id);
        if let Ok(output) = Command::new("pgrep")
            .arg("-f")
            .arg(&pattern)
            .output()
        {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                if !stdout.trim().is_empty() {
                    return false; // Found a process
                }
            }
        }

        // Also check for token-based processes if token is provided
        if let Some(tunnel_token) = token {
            let token_search = if tunnel_token.len() > 30 {
                &tunnel_token[..30]
            } else {
                tunnel_token
            };
            
            // Try multiple patterns to find token-based processes
            let patterns = vec![
                format!("cloudflared.*tunnel.*run.*--token.*{}", token_search),
                format!("cloudflared.*--token.*{}", token_search),
                format!("--token.*{}", token_search),
            ];
            
            for token_pattern in patterns {
                if let Ok(output) = Command::new("pgrep")
                    .arg("-f")
                    .arg(&token_pattern)
                    .output()
                {
                    if output.status.success() {
                        let stdout = String::from_utf8_lossy(&output.stdout);
                        if !stdout.trim().is_empty() {
                            return false; // Found a token-based process
                        }
                    }
                }
            }
        }
    }

    true // No processes found
}

/**
 * Poll tunnel status via API until it changes or timeout
 * Returns the final status and whether it changed
 */
pub async fn poll_tunnel_status(
    client: &crate::cloudflare::CloudflareClient,
    account_id: &str,
    tunnel_id: &str,
    initial_status: &str,
    max_poll_time_ms: u64,
    poll_interval_ms: u64,
) -> anyhow::Result<(String, bool)> {
    use std::time::Instant;
    use tokio::time::sleep;
    use std::time::Duration;

    let start_time = Instant::now();
    let max_duration = Duration::from_millis(max_poll_time_ms);
    let interval = Duration::from_millis(poll_interval_ms);

    println!("[poll_tunnel_status] Starting status polling for tunnel {}", tunnel_id);
    println!("[poll_tunnel_status]   Initial status: {}", initial_status);
    println!("[poll_tunnel_status]   Max poll time: {}ms", max_poll_time_ms);
    println!("[poll_tunnel_status]   Poll interval: {}ms", poll_interval_ms);

    loop {
        // Check if we've exceeded max time
        if start_time.elapsed() >= max_duration {
            println!("[poll_tunnel_status] Max poll time reached, returning current status");
            // Get final status
            match client.get_tunnel(account_id, tunnel_id).await {
                Ok(tunnel) => {
                    let final_status = tunnel.status;
                    let changed = final_status != initial_status;
                    println!("[poll_tunnel_status] Final status: {} (changed: {})", final_status, changed);
                    return Ok((final_status, changed));
                }
                Err(e) => {
                    println!("[poll_tunnel_status] Error getting final status: {}", e);
                    return Ok((initial_status.to_string(), false));
                }
            }
        }

        // Poll current status
        match client.get_tunnel(account_id, tunnel_id).await {
            Ok(tunnel) => {
                let current_status = tunnel.status;
                println!("[poll_tunnel_status] Current status: {} (elapsed: {:?})", 
                    current_status, start_time.elapsed());

                // Check if status changed
                if current_status != initial_status {
                    println!("[poll_tunnel_status] ✓ Status changed from '{}' to '{}'", 
                        initial_status, current_status);
                    return Ok((current_status, true));
                }
            }
            Err(e) => {
                println!("[poll_tunnel_status] Error polling status: {}", e);
                // Continue polling despite error
            }
        }

        // Wait before next poll
        sleep(interval).await;
    }
}

/**
 * Perform multi-stage cleanup to stop all active connections
 * This function orchestrates all cleanup stages with verification between stages
 */
pub async fn perform_multi_stage_cleanup(
    tunnel_id: &str,
    credentials_path: Option<&PathBuf>,
    token: Option<&str>,
    account_id: &str,
    client: &crate::cloudflare::CloudflareClient,
) -> CleanupResult {
    use tokio::time::sleep;
    use std::time::Duration;

    println!("[multi_stage_cleanup] ===== Starting multi-stage cleanup for tunnel: {} =====", tunnel_id);
    
    let mut result = CleanupResult {
        success: false,
        completed_stage: 0,
        final_status: "unknown".to_string(),
        processes_killed: 0,
        connections_cleared: false,
        error_message: None,
    };

    // Get initial tunnel status
    let initial_status = match client.get_tunnel(account_id, tunnel_id).await {
        Ok(tunnel) => {
            let status = tunnel.status.clone();
            println!("[multi_stage_cleanup] Initial tunnel status: {}", status);
            status
        }
        Err(e) => {
            println!("[multi_stage_cleanup] ⚠ Could not get initial status: {}", e);
            "unknown".to_string()
        }
    };

    // Stage 1: Local Process Termination
    println!("[multi_stage_cleanup] ===== Stage 1: Local Process Termination =====");
    result.completed_stage = 1;

    // Stop tracked tunnel process gracefully
    let was_running = is_tunnel_running(tunnel_id);
    if was_running {
        println!("[multi_stage_cleanup] Stopping tracked tunnel process...");
        let _ = stop_tunnel(tunnel_id);
    }

    // Force-kill tunnel-specific processes (including token-based ones)
    println!("[multi_stage_cleanup] Force-killing tunnel-specific processes...");
    let _ = force_kill_tunnel_processes_with_token(tunnel_id, token);
    result.processes_killed += 1;

    // Verify no processes are running (including token-based ones)
    if verify_no_processes_running_with_token(tunnel_id, token) {
        println!("[multi_stage_cleanup] ✓ Stage 1: No processes running");
    } else {
        println!("[multi_stage_cleanup] ⚠ Stage 1: Some processes may still be running");
    }

    // Wait for processes to terminate
    println!("[multi_stage_cleanup] Waiting {}ms for processes to terminate...", STAGE_1_WAIT_MS);
    sleep(Duration::from_millis(STAGE_1_WAIT_MS)).await;

    // Stage 2: CLI Cleanup (for locally managed tunnels)
    println!("[multi_stage_cleanup] ===== Stage 2: CLI Cleanup =====");
    result.completed_stage = 2;

    let cli_cleanup_success = cleanup_tunnel_connections(tunnel_id, credentials_path, token).is_ok();
    if cli_cleanup_success {
        println!("[multi_stage_cleanup] ✓ Stage 2: CLI cleanup succeeded");
    } else {
        println!("[multi_stage_cleanup] ⚠ Stage 2: CLI cleanup failed or skipped (may be remotely managed)");
    }

    // Wait after CLI cleanup
    println!("[multi_stage_cleanup] Waiting {}ms after CLI cleanup...", STAGE_2_WAIT_MS);
    sleep(Duration::from_millis(STAGE_2_WAIT_MS)).await;

    // Stage 3: API-Based Connection Verification
    println!("[multi_stage_cleanup] ===== Stage 3: API-Based Connection Verification =====");
    result.completed_stage = 3;

    let (status_after_poll, status_changed) = match poll_tunnel_status(
        client,
        account_id,
        tunnel_id,
        &initial_status,
        STAGE_3_MAX_POLL_TIME_MS,
        STAGE_3_POLL_INTERVAL_MS,
    ).await {
        Ok((status, changed)) => (status, changed),
        Err(e) => {
            println!("[multi_stage_cleanup] ⚠ Stage 3: Error polling status: {}", e);
            (initial_status.clone(), false)
        }
    };

    result.final_status = status_after_poll.clone();
    
    if status_changed {
        println!("[multi_stage_cleanup] ✓ Stage 3: Status changed, connections may be clearing");
        // If status changed from healthy, connections are clearing
        if initial_status == "healthy" && status_after_poll != "healthy" {
            result.connections_cleared = true;
        }
    } else {
        println!("[multi_stage_cleanup] ⚠ Stage 3: Status did not change, may need more aggressive cleanup");
    }

    // Stage 4: Aggressive Process Cleanup (only if still healthy)
    if status_after_poll == "healthy" {
        println!("[multi_stage_cleanup] ===== Stage 4: Aggressive Process Cleanup =====");
        result.completed_stage = 4;

        println!("[multi_stage_cleanup] Tunnel still healthy, killing ALL cloudflared processes...");
        match kill_all_cloudflared_processes() {
            Ok(killed) => {
                result.processes_killed += killed;
                println!("[multi_stage_cleanup] ✓ Stage 4: Killed {} additional processes", killed);
            }
            Err(e) => {
                println!("[multi_stage_cleanup] ⚠ Stage 4: Error killing all processes: {}", e);
            }
        }

        // Verify no processes (including token-based ones)
        if verify_no_processes_running_with_token(tunnel_id, token) {
            println!("[multi_stage_cleanup] ✓ Stage 4: No processes running");
        }

        // Wait after aggressive cleanup
        println!("[multi_stage_cleanup] Waiting {}ms after aggressive cleanup...", STAGE_4_WAIT_MS);
        sleep(Duration::from_millis(STAGE_4_WAIT_MS)).await;
    } else {
        println!("[multi_stage_cleanup] Skipping Stage 4 (tunnel not healthy)");
    }

    // Stage 5: Extended Wait Period
    println!("[multi_stage_cleanup] ===== Stage 5: Extended Wait Period =====");
    result.completed_stage = 5;

    let wait_start = std::time::Instant::now();
    let max_wait = Duration::from_millis(STAGE_5_MAX_WAIT_MS);
    let poll_interval = Duration::from_millis(STAGE_5_POLL_INTERVAL_MS);

    println!("[multi_stage_cleanup] Waiting up to {}ms for connections to clear...", STAGE_5_MAX_WAIT_MS);
    
    loop {
        if wait_start.elapsed() >= max_wait {
            println!("[multi_stage_cleanup] Max wait time reached");
            break;
        }

        // Check status periodically
        match client.get_tunnel(account_id, tunnel_id).await {
            Ok(tunnel) => {
                let current_status = tunnel.status;
                result.final_status = current_status.clone();
                
                if current_status != "healthy" {
                    println!("[multi_stage_cleanup] ✓ Status changed to '{}', connections cleared", current_status);
                    result.connections_cleared = true;
                    break;
                }
                
                println!("[multi_stage_cleanup] Status still '{}', waiting... (elapsed: {:?})", 
                    current_status, wait_start.elapsed());
            }
            Err(e) => {
                println!("[multi_stage_cleanup] ⚠ Error checking status: {}", e);
            }
        }

        sleep(poll_interval).await;
    }

    // Stage 6: Final Verification
    println!("[multi_stage_cleanup] ===== Stage 6: Final Verification =====");
    result.completed_stage = 6;

    // Final status check
    match client.get_tunnel(account_id, tunnel_id).await {
        Ok(tunnel) => {
            result.final_status = tunnel.status.clone();
            println!("[multi_stage_cleanup] Final tunnel status: {}", result.final_status);
            
            if result.final_status != "healthy" {
                result.connections_cleared = true;
            }
        }
        Err(e) => {
            println!("[multi_stage_cleanup] ⚠ Could not get final status: {}", e);
        }
    }

    // Final process verification (including token-based ones)
    if verify_no_processes_running_with_token(tunnel_id, token) {
        println!("[multi_stage_cleanup] ✓ Final verification: No processes running");
    } else {
        println!("[multi_stage_cleanup] ⚠ Final verification: Some processes may still be running");
    }

    // Determine success (check both tunnel ID and token-based processes)
    result.success = result.final_status != "healthy" || verify_no_processes_running_with_token(tunnel_id, token);
    
    if result.success {
        println!("[multi_stage_cleanup] ===== Multi-stage cleanup completed successfully =====");
    } else {
        println!("[multi_stage_cleanup] ===== Multi-stage cleanup completed with warnings =====");
        result.error_message = Some(format!("Tunnel status: {}, connections may still be active", result.final_status));
    }

    result
}

