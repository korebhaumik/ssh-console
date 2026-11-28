//! Bounded, read-only Linux snapshots. Missing tools remain explicit, never zeroes.
use super::*;
use std::time::{Duration, Instant};

/// Fast-changing Linux details, polled on the host-details cadence.
pub const HOST_DETAILS_COMMAND: &str = r#"printf '===HOST:system===\n'; uname -sr; . /etc/os-release 2>/dev/null; printf '%s\n' "$PRETTY_NAME"; printf '===HOST:memory===\n'; head -40 /proc/meminfo; printf '===HOST:disk===\n'; df -PT / | tail -1; df -Pi / | tail -1; printf '===HOST:network===\n'; cat /proc/net/route; printf '===HOST:counters===\n'; head -50 /proc/net/dev; printf '===HOST:sockets===\n'; if command -v ss >/dev/null 2>&1; then ss -H -tulnp 2>&1 | head -40; else echo 'unavailable: ss is not installed'; fi; printf '===HOST:processes===\n'; ps -eo pid=,user=,pcpu=,rss=,comm= --sort=-pcpu 2>&1 | head -6"#;
/// Firewall and fail2ban status. `fail2ban-client` starts a Python process, so
/// these sections are polled far less often and carried between snapshots.
pub const HOST_SECURITY_COMMAND: &str = r#"printf '===HOST:firewall===\n'; if command -v ufw >/dev/null 2>&1; then ufw status 2>&1 | head -2; else echo 'unavailable: ufw is not installed'; fi; printf '===HOST:fail2ban===\n'; if command -v fail2ban-client >/dev/null 2>&1; then fail2ban-client status 2>&1 | head -3; else echo 'unavailable: fail2ban is not installed'; fi"#;

#[derive(Clone, Debug, Default)]
pub struct HostDetails {
    pub kernel: String,
    pub distribution: String,
    pub cache_bytes: Option<f64>,
    pub swap_pct: Option<f64>,
    pub disk_device: String,
    pub disk_format: String,
    pub inode_pct: String,
    pub network: Option<Network>,
    pub sockets: Vec<Socket>,
    pub sockets_error: Option<String>,
    pub processes: Vec<Process>,
    pub processes_error: Option<String>,
    pub firewall: String,
    pub fail2ban: String,
}
#[derive(Clone, Debug)]
pub struct Network {
    pub interface: String,
    pub rx: u64,
    pub tx: u64,
    pub rx_rate: Option<f64>,
    pub tx_rate: Option<f64>,
}
#[derive(Clone, Debug)]
pub struct Socket {
    pub protocol: String,
    pub address: String,
    pub port: String,
    pub process: String,
}
#[derive(Clone, Debug)]
pub struct Process {
    pub pid: u32,
    pub user: String,
    pub cpu: f64,
    pub rss: f64,
    pub name: String,
}
#[derive(Clone, Debug, Default)]
pub struct SshDetails {
    pub cipher: String,
    pub fingerprint: String,
}

pub fn parse_host_details(text: &str) -> Result<HostDetails> {
    let sections: std::collections::HashMap<_, _> = text
        .split("===HOST:")
        .skip(1)
        .filter_map(|part| part.split_once("===\n"))
        .collect();
    let section = |name: &str| sections.get(name).copied().unwrap_or("").trim();
    let mut system = section("system").lines();
    let kernel = system.next().unwrap_or("").to_string();
    if !kernel.starts_with("Linux ") {
        bail!("Extended telemetry requires a Linux host");
    }
    let mem: std::collections::HashMap<_, _> = section("memory")
        .lines()
        .filter_map(|line| {
            let (key, value) = line.split_once(':')?;
            let n = value.split_whitespace().next()?.parse::<f64>().ok()?;
            (n.is_finite() && n >= 0.0).then_some((key, n * 1024.0))
        })
        .collect();
    let disk: Vec<_> = section("disk")
        .lines()
        .next()
        .unwrap_or("")
        .split_whitespace()
        .collect();
    let swap_pct = mem
        .get("SwapTotal")
        .zip(mem.get("SwapFree"))
        .map(|(total, free)| {
            if *total > 0.0 {
                ((total - free) / total * 100.0).clamp(0.0, 100.0)
            } else {
                0.0
            }
        });
    let interface = section("network").lines().find_map(|line| {
        let mut p = line.split_whitespace();
        let name = p.next()?;
        (p.next()? == "00000000" && name != "lo").then_some(name)
    });
    let counters: Vec<_> = section("counters")
        .lines()
        .filter_map(|line| {
            let (name, rest) = line.split_once(':')?;
            let p: Vec<_> = rest.split_whitespace().collect();
            Some((
                name.trim(),
                p.first()?.parse::<u64>().ok()?,
                p.get(8)?.parse::<u64>().ok()?,
            ))
        })
        .filter(|(name, _, _)| *name != "lo")
        .collect();
    let network = counters
        .iter()
        .find(|(name, _, _)| Some(*name) == interface)
        .or_else(|| counters.first())
        .map(|(name, rx, tx)| Network {
            interface: (*name).into(),
            rx: *rx,
            tx: *tx,
            rx_rate: None,
            tx_rate: None,
        });
    let sockets: Vec<_> = section("sockets")
        .lines()
        .filter_map(|line| {
            let p: Vec<_> = line.split_whitespace().collect();
            if !matches!(p.first().copied(), Some("tcp" | "udp" | "tcp6" | "udp6")) {
                return None;
            }
            let address = *p.get(4)?;
            let (address, port) = address.rsplit_once(':')?;
            let process = line
                .split("users:((\"")
                .nth(1)
                .and_then(|p| p.split('"').next())
                .unwrap_or("—");
            Some(Socket {
                protocol: p[0].to_ascii_uppercase(),
                address: address.into(),
                port: port.into(),
                process: process.into(),
            })
        })
        .take(40)
        .collect();
    let processes: Vec<_> = section("processes")
        .lines()
        .filter_map(|line| {
            let p: Vec<_> = line.split_whitespace().collect();
            let cpu = p.get(2)?.parse::<f64>().ok()?;
            let rss = p.get(3)?.parse::<f64>().ok()? * 1024.0;
            if !cpu.is_finite() || cpu < 0.0 || !rss.is_finite() || rss < 0.0 {
                return None;
            }
            Some(Process {
                pid: p.first()?.parse().ok()?,
                user: p.get(1)?.to_string(),
                cpu,
                rss,
                name: p.get(4)?.to_string(),
            })
        })
        .take(6)
        .collect();
    let status = |name: &str| {
        let value = section(name);
        if value.is_empty() {
            "Unavailable".into()
        } else {
            value.chars().take(240).collect::<String>()
        }
    };
    let failure =
        |name: &str, empty: bool| (empty && !section(name).is_empty()).then(|| status(name));
    Ok(HostDetails {
        kernel,
        distribution: system.next().unwrap_or("").into(),
        cache_bytes: mem.get("Cached").copied(),
        swap_pct,
        disk_device: disk.first().unwrap_or(&"—").to_string(),
        disk_format: disk.get(1).unwrap_or(&"—").to_string(),
        inode_pct: section("disk")
            .lines()
            .nth(1)
            .and_then(|s| s.split_whitespace().nth(4))
            .unwrap_or("—")
            .into(),
        network,
        sockets_error: failure("sockets", sockets.is_empty()),
        sockets,
        processes_error: failure("processes", processes.is_empty()),
        processes,
        firewall: status("firewall"),
        fail2ban: status("fail2ban"),
    })
}

/// Rates require two samples of the same interface; resets never become huge spikes.
pub fn network_rates(
    current: &mut HostDetails,
    previous: Option<(&HostDetails, Instant)>,
    now: Instant,
) {
    if let Some(network) = &mut current.network {
        network.rx_rate = None;
        network.tx_rate = None;
    }
    if let Some((previous, then)) = previous
        && let (Some(current), Some(previous)) = (&mut current.network, &previous.network)
        && current.interface == previous.interface
        && let Some(elapsed) = now.checked_duration_since(then)
        && elapsed >= Duration::from_millis(1)
    {
        current.rx_rate = current
            .rx
            .checked_sub(previous.rx)
            .map(|n| n as f64 / elapsed.as_secs_f64());
        current.tx_rate = current
            .tx
            .checked_sub(previous.tx)
            .map(|n| n as f64 / elapsed.as_secs_f64());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SNAPSHOT: &str = "===HOST:system===\nLinux 6.8\nUbuntu 24.04\n===HOST:memory===\nCached: 1024 kB\nSwapTotal: 100 kB\nSwapFree: 25 kB\n===HOST:disk===\n/dev/vda1 ext4 100 40 60 40% /\n/dev/vda1 100 12 88 12% /\n===HOST:network===\neth0 00000000 1\n===HOST:counters===\neth0: 100 0 0 0 0 0 0 0 200 0\n===HOST:sockets===\ntcp LISTEN 0 128 [::]:22 [::]:* users:((\"sshd\",pid=1,fd=3))\n===HOST:processes===\n12 root 2.4 1024 dockerd\n===HOST:firewall===\nERROR: permission denied\n===HOST:fail2ban===\nunavailable: fail2ban is not installed\n";
    #[test]
    fn linux_details_preserve_ipv6_and_unavailable_security() {
        let d = parse_host_details(SNAPSHOT).unwrap();
        assert_eq!(d.sockets[0].address, "[::]");
        assert_eq!(d.sockets[0].process, "sshd");
        assert_eq!(d.processes[0].rss, 1048576.0);
        assert_eq!(d.swap_pct, Some(75.0));
        assert_eq!(d.cache_bytes, Some(1048576.0));
        assert!(d.firewall.contains("permission denied"));
        assert!(parse_host_details("Darwin").is_err());
        let missing = parse_host_details(
            "===HOST:system===\nLinux 6.8\n===HOST:sockets===\nunavailable: ss is not installed\n",
        )
        .unwrap();
        assert!(missing.network.is_none());
        assert!(missing.sockets_error.unwrap().contains("not installed"));
    }
    #[test]
    fn rates_handle_first_sample_interface_change_and_counter_reset() {
        let now = Instant::now();
        let previous = parse_host_details(SNAPSHOT).unwrap();
        let mut current = previous.clone();
        network_rates(&mut current, None, now);
        assert_eq!(current.network.as_ref().unwrap().rx_rate, None);
        current.network.as_mut().unwrap().rx = 500;
        network_rates(
            &mut current,
            Some((&previous, now)),
            now + Duration::from_secs(2),
        );
        assert_eq!(current.network.as_ref().unwrap().rx_rate, Some(200.0));
        current.network.as_mut().unwrap().rx = 1;
        network_rates(
            &mut current,
            Some((&previous, now)),
            now + Duration::from_secs(2),
        );
        assert_eq!(current.network.as_ref().unwrap().rx_rate, None);
        current.network.as_mut().unwrap().interface = "wlan0".into();
        network_rates(
            &mut current,
            Some((&previous, now)),
            now + Duration::from_secs(2),
        );
        assert_eq!(current.network.as_ref().unwrap().rx_rate, None);
    }
}
