use serde::Serialize;
#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
use std::process::Command;

fn hidden_cmd(program: &str) -> std::process::Command {
    let mut cmd = std::process::Command::new(program);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000);
    cmd
}

#[derive(Serialize)]
pub struct DnsPing {
    pub id: String,
    pub name: String,
    pub primary: String,
    pub secondary: String,
    pub ms: Option<u32>,
}

fn ping_host(ip: &str) -> Option<u32> {
    // Ejecuta 2 pings rápidos con timeout de 800ms y lee el último "<tiempo>ms"
    let out = hidden_cmd("ping").args(["-n", "2", "-w", "800", ip]).output().ok()?;
    let txt = String::from_utf8_lossy(&out.stdout);

    let mut samples = Vec::new();
    for token in txt.split_whitespace() {
        let low = token.to_lowercase();
        if let Some(idx) = low.find("ms") {
            let before = &low[..idx];
            if let Some(val_str) = before.split(['=', '<']).last() {
                if let Ok(ms) = val_str.trim().parse::<u32>() {
                    samples.push(ms);
                }
            }
        }
    }

    if samples.is_empty() {
        None
    } else {
        let sum: u32 = samples.iter().sum();
        Some(sum / (samples.len() as u32))
    }
}

#[tauri::command]
pub async fn test_dns_pings() -> Result<Vec<DnsPing>, String> {
    tauri::async_runtime
        ::spawn_blocking(|| {
            let providers = [
                ("cloudflare", "Cloudflare", "1.1.1.1", "1.0.0.1"),
                ("google", "Google DNS", "8.8.8.8", "8.8.4.4"),
                ("quad9", "Quad9", "9.9.9.9", "149.112.112.112"),
            ];

            let handles: Vec<_> = providers
                .into_iter()
                .map(|(id, name, primary, secondary)| {
                    std::thread::spawn(move || DnsPing {
                        id: id.to_string(),
                        name: name.to_string(),
                        primary: primary.to_string(),
                        secondary: secondary.to_string(),
                        ms: ping_host(primary),
                    })
                })
                .collect();

            handles
                .into_iter()
                .filter_map(|h| h.join().ok())
                .collect()
        }).await
        .map_err(|e| format!("Error en tarea de ping: {}", e))
}

#[tauri::command]
pub async fn set_dns_provider(provider: String) -> Result<String, String> {
    tauri::async_runtime
        ::spawn_blocking(move || {
            let script = match provider.as_str() {
                "cloudflare" => {
                    "Get-NetAdapter -Physical | Where-Object { $_.Status -eq 'Up' } | Set-DnsClientServerAddress -ServerAddresses ('1.1.1.1','1.0.0.1'); ipconfig /flushdns | Out-Null"
                }
                "google" => {
                    "Get-NetAdapter -Physical | Where-Object { $_.Status -eq 'Up' } | Set-DnsClientServerAddress -ServerAddresses ('8.8.8.8','8.8.4.4'); ipconfig /flushdns | Out-Null"
                }
                "quad9" => {
                    "Get-NetAdapter -Physical | Where-Object { $_.Status -eq 'Up' } | Set-DnsClientServerAddress -ServerAddresses ('9.9.9.9','149.112.112.112'); ipconfig /flushdns | Out-Null"
                }
                "dhcp" => {
                    "Get-NetAdapter -Physical | Where-Object { $_.Status -eq 'Up' } | Set-DnsClientServerAddress -ResetServerAddresses; ipconfig /flushdns | Out-Null"
                }
                _ => {
                    return Err("Proveedor DNS inválido.".to_string());
                }
            };

            let out = hidden_cmd("powershell")
                .args(["-NoProfile", "-Command", script])
                .output()
                .map_err(|e| format!("Error ejecutando PowerShell: {}", e))?;

            if !out.status.success() {
                return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
            }

            let label = match provider.as_str() {
                "cloudflare" => "Cloudflare (1.1.1.1)",
                "google" => "Google DNS (8.8.8.8)",
                "quad9" => "Quad9 (9.9.9.9)",
                _ => "Automático (DHCP)",
            };

            Ok(format!("DNS aplicado: {} (caché DNS vaciada).", label))
        }).await
        .map_err(|e| format!("Error aplicando DNS: {}", e))?
}
