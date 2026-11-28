mod telemetry;
pub use telemetry::*;

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub auth_mode: String,
    pub save_credentials: bool,
    pub updated_at: i64,
}

#[derive(Clone, Default, Serialize, Deserialize, zeroize::Zeroize, zeroize::ZeroizeOnDrop)]
#[serde(rename_all = "camelCase")]
pub struct Credentials {
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub private_key: String,
    #[serde(default)]
    pub passphrase: String,
}

#[derive(Clone)]
pub struct Connect {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub credentials: Credentials,
}

#[derive(Clone, Debug, Default)]
pub struct Usage {
    pub total: f64,
    pub used: f64,
    pub available: f64,
    pub pct: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Metrics {
    pub cpu: f64,
    pub cpus: usize,
    pub mem: Option<Usage>,
    pub disk: Option<Usage>,
    pub uptime: u64,
    pub load: [f64; 3],
    pub hostname: String,
}

#[derive(Clone, Debug, Default)]
pub struct Container {
    pub id: String,
    pub name: String,
    pub image: String,
    pub status: String,
    pub state: String,
    pub ports: String,
    pub cpu: String,
    pub memory: String,
}
impl Container {
    pub fn short_id(&self) -> &str {
        &self.id[..self.id.len().min(12)]
    }
    pub fn running(&self) -> bool {
        self.state == "running" || self.status.to_lowercase().starts_with("up")
    }
    /// Published ports in a compact, readable form: wildcard bind addresses are
    /// dropped, the IPv4/IPv6 duplicates Docker lists for one mapping are merged,
    /// and `->` becomes `→`. Specific bind addresses such as 127.0.0.1 are kept.
    pub fn port_mappings(&self) -> Vec<String> {
        let mut mappings: Vec<String> = vec![];
        for port in self
            .ports
            .split(',')
            .map(str::trim)
            .filter(|p| !p.is_empty())
        {
            let compact = ["0.0.0.0:", ":::", "[::]:"]
                .iter()
                .find_map(|wildcard| port.strip_prefix(wildcard))
                .unwrap_or(port)
                .replace("->", "→");
            if !mappings.contains(&compact) {
                mappings.push(compact);
            }
        }
        mappings
    }
    pub fn cpu_pct(&self) -> f32 {
        self.cpu.trim_end_matches('%').parse().unwrap_or(0.0)
    }
    /// CPU share with the same one-decimal precision as the dashboard total.
    pub fn cpu_label(&self) -> String {
        if self.cpu.is_empty() {
            "—".into()
        } else {
            format!("{:.1}%", self.cpu_pct())
        }
    }
    pub fn memory_used_bytes(&self) -> f64 {
        self.memory_parts().map(|(used, _)| used).unwrap_or(0.0)
    }
    /// Docker stats accepts binary and decimal units, with or without spaces.
    pub fn memory_parts(&self) -> Option<(f64, f64)> {
        fn bytes(value: &str) -> Option<f64> {
            let value = value.trim();
            let end = value
                .find(|c: char| !c.is_ascii_digit() && c != '.')
                .unwrap_or(value.len());
            let number: f64 = value[..end].parse().ok()?;
            let factor = match value[end..].trim().to_ascii_lowercase().as_str() {
                "b" | "" => 1.0,
                "kib" => 1024.0,
                "mib" => 1024.0_f64.powi(2),
                "gib" => 1024.0_f64.powi(3),
                "tib" => 1024.0_f64.powi(4),
                "kb" => 1000.0,
                "mb" => 1000.0_f64.powi(2),
                "gb" => 1000.0_f64.powi(3),
                "tb" => 1000.0_f64.powi(4),
                _ => return None,
            };
            let bytes = number * factor;
            (bytes.is_finite() && bytes >= 0.0).then_some(bytes)
        }
        let (used, limit) = self.memory.split_once('/')?;
        Some((bytes(used)?, bytes(limit)?))
    }
    pub fn category(&self) -> &str {
        let image = self.image.to_lowercase();
        for (words, label) in [
            (
                &["nginx", "caddy", "apache", "traefik", "envoy", "haproxy"][..],
                "Web / Proxy",
            ),
            (
                &[
                    "postgres",
                    "mysql",
                    "mariadb",
                    "mongo",
                    "redis",
                    "cockroach",
                    "cassandra",
                    "clickhouse",
                    "memcached",
                ],
                "Database",
            ),
            (
                &["node", "next", "react", "vue", "bun", "deno", "express"],
                "Node / Web",
            ),
            (&["python", "django", "flask", "fastapi"], "Python"),
            (&["golang"], "Go"),
            (&["rust"], "Rust"),
            (&["alpine", "ubuntu", "debian", "centos", "arch"], "OS Base"),
            (&["rabbitmq", "kafka", "nats"], "Message Queue"),
        ] {
            if words.iter().any(|w| image.contains(w)) {
                return label;
            }
        }
        "Container"
    }
}

#[derive(Clone, Default)]
pub struct LogsOptions {
    pub tail: u32,
    pub timestamps: bool,
    pub since: String,
    pub until: String,
}

pub fn container_id(id: &str) -> Result<&str> {
    if id.is_empty()
        || id.starts_with('-')
        || !id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_.-".contains(&c))
    {
        bail!("Invalid container name or id");
    }
    Ok(id)
}

pub fn logs_command(id: &str, opts: &LogsOptions) -> Result<String> {
    let mut cmd = format!("docker logs --tail {}", opts.tail.clamp(10, 5000));
    if opts.timestamps {
        cmd.push_str(" -t");
    }
    for (flag, value) in [("--since", &opts.since), ("--until", &opts.until)] {
        if !value.trim().is_empty() {
            if !value
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"_.:-+TZ ".contains(&c))
            {
                bail!("Invalid log time range");
            }
            cmd.push_str(&format!(" {flag} '{}'", value.trim()));
        }
    }
    Ok(format!("{cmd} {} 2>&1", container_id(id)?))
}

pub fn docker_shell(id: &str) -> Result<String> {
    let id = container_id(id)?;
    Ok(["/bin/bash", "bash", "/bin/sh", "sh"]
        .map(|s| format!("docker exec -it {id} {s}"))
        .join(" || "))
}

pub const METRICS_COMMAND: &str = "cat /proc/stat | head -5; echo '===METRICS_SEP==='; free -b; echo '===METRICS_SEP==='; df -B1 /; echo '===METRICS_SEP==='; cat /proc/uptime; cat /proc/loadavg; echo '===METRICS_SEP==='; hostname; nproc";

/// One remote command samples CPU counters twice, so each poll opens one channel.
pub fn metrics_sample_command() -> String {
    format!("head -5 /proc/stat; echo '{METRICS_SAMPLE}'; sleep 0.5; {METRICS_COMMAND}")
}
const METRICS_SAMPLE: &str = "===METRICS_SAMPLE===";

/// Splits `metrics_sample_command` output into the two samples `parse_metrics` compares.
pub fn parse_metrics_sample(text: &str) -> Result<Metrics> {
    let (first, second) = text.split_once(METRICS_SAMPLE).ok_or_else(|| {
        anyhow::anyhow!("Host telemetry requires Linux /proc, free, df and nproc")
    })?;
    parse_metrics(first, second)
}

/// Fills stats for running containers from the previous snapshot when a poll
/// skipped `docker stats`, so hidden-view polling never blanks known values.
pub fn carry_stats(containers: &mut [Container], previous: &[Container]) {
    for c in containers.iter_mut().filter(|c| c.running()) {
        if let Some(old) = previous.iter().find(|old| old.id == c.id) {
            c.cpu.clone_from(&old.cpu);
            c.memory.clone_from(&old.memory);
        }
    }
}

pub fn cpu_times(s: &str) -> Option<(f64, f64)> {
    let numbers: Vec<f64> = s
        .lines()
        .find(|s| s.starts_with("cpu "))?
        .split_whitespace()
        .skip(1)
        .map(str::parse)
        .collect::<std::result::Result<_, _>>()
        .ok()?;
    if numbers.len() < 4 {
        return None;
    }
    // Linux guest counters are already included in user/nice.
    Some((
        numbers[3] + numbers.get(4).copied().unwrap_or(0.0),
        numbers.iter().take(8).sum(),
    ))
}

pub fn parse_metrics(first: &str, second: &str) -> Result<Metrics> {
    let parts: Vec<&str> = second.split("===METRICS_SEP===").map(str::trim).collect();
    if parts.len() != 5 {
        bail!("Host telemetry requires Linux /proc, free, df and nproc");
    }
    let (a_idle, a_total) =
        cpu_times(first).ok_or_else(|| anyhow::anyhow!("CPU counters unavailable"))?;
    let (b_idle, b_total) =
        cpu_times(parts[0]).ok_or_else(|| anyhow::anyhow!("CPU counters unavailable"))?;
    let cpu = if b_total > a_total {
        (100.0 * (1.0 - (b_idle - a_idle) / (b_total - a_total))).clamp(0.0, 100.0)
    } else {
        0.0
    };
    let usage = |total: &str, used: &str, available: &str| -> Option<Usage> {
        let (total, used, available) = (
            total.parse::<f64>().ok()?,
            used.parse::<f64>().ok()?,
            available.parse::<f64>().ok()?,
        );
        Some(Usage {
            total,
            used,
            available,
            pct: if total > 0.0 {
                used / total * 100.0
            } else {
                0.0
            },
        })
    };
    let mem = parts[1]
        .lines()
        .find(|l| l.starts_with("Mem:"))
        .and_then(|l| {
            let p: Vec<_> = l.split_whitespace().collect();
            usage(p.get(1)?, p.get(2)?, p.get(6)?)
        });
    let disk = parts[2].lines().nth(1).and_then(|l| {
        let p: Vec<_> = l.split_whitespace().collect();
        usage(p.get(1)?, p.get(2)?, p.get(3)?)
    });
    let mut uptime_load = parts[3].lines();
    let uptime = uptime_load
        .next()
        .unwrap_or("")
        .split_whitespace()
        .next()
        .unwrap_or("0")
        .parse::<f64>()
        .unwrap_or(0.0) as u64;
    let mut load = [0.0; 3];
    for (i, n) in uptime_load
        .next()
        .unwrap_or("")
        .split_whitespace()
        .take(3)
        .enumerate()
    {
        load[i] = n.parse().unwrap_or(0.0);
    }
    let mut host = parts[4].lines();
    Ok(Metrics {
        cpu,
        cpus: parts[4].lines().last().unwrap_or("0").parse().unwrap_or(0),
        mem,
        disk,
        uptime,
        load,
        hostname: host.next().unwrap_or("").into(),
    })
}

pub fn parse_containers(ps: &str, stats: &str) -> Vec<Container> {
    let stats: Vec<Value> = stats
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    ps.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|v| {
            let get = |key| v[key].as_str().unwrap_or("").to_string();
            let id = get("ID");
            if container_id(&id).is_err() {
                return None;
            }
            let mut c = Container {
                id,
                name: get("Names").split(',').next().unwrap_or("").into(),
                image: get("Image"),
                status: get("Status"),
                state: get("State"),
                ports: get("Ports"),
                ..Default::default()
            };
            if let Some(s) = stats.iter().find(|s| {
                ["ID", "Container", "Name"].iter().any(|key| {
                    s[key].as_str().is_some_and(|s| {
                        s == c.id || s == c.short_id() || s.trim_start_matches('/') == c.name
                    })
                })
            }) {
                c.cpu = s["CPUPerc"]
                    .as_str()
                    .or(s["CPUPct"].as_str())
                    .unwrap_or("")
                    .into();
                c.memory = s["MemUsage"]
                    .as_str()
                    .or(s["Memory"].as_str())
                    .unwrap_or("")
                    .into();
            }
            Some(c)
        })
        .collect()
}

pub fn bytes(n: f64) -> String {
    if n <= 0.0 {
        return "0 B".into();
    }
    let units = ["B", "KiB", "MiB", "GiB", "TiB"];
    let i = ((n.ln() / 1024_f64.ln()).floor() as usize).min(4);
    format!("{:.1} {}", n / 1024_f64.powi(i as i32), units[i])
}
pub fn uptime(n: u64) -> String {
    if n >= 86400 {
        format!("{}d {}h", n / 86400, n % 86400 / 3600)
    } else if n >= 3600 {
        format!("{}h {}m", n / 3600, n % 3600 / 60)
    } else {
        format!("{}m", n / 60)
    }
}

/// Why the container list could not be read, so the dashboard can explain the
/// cause and suggest a next step instead of echoing raw remote output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockerIssue {
    NotInstalled,
    PermissionDenied,
    DaemonUnavailable,
    TimedOut,
    Other,
}

impl DockerIssue {
    /// Classifies a Docker listing error from its (already bounded) message.
    pub fn classify(error: &str) -> Self {
        let error = error.to_ascii_lowercase();
        let has = |needle: &str| error.contains(needle);
        if has("not installed") || has("command not found") || has("docker: not found") {
            Self::NotInstalled
        } else if has("permission denied") && (has("docker.sock") || has("docker daemon socket")) {
            Self::PermissionDenied
        } else if has("cannot connect to the docker daemon") || has("is the docker daemon running")
        {
            Self::DaemonUnavailable
        } else if has("timed out") {
            Self::TimedOut
        } else {
            Self::Other
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::NotInstalled => "Docker isn't installed on this host",
            Self::PermissionDenied => "No permission to use Docker",
            Self::DaemonUnavailable => "The Docker daemon isn't running",
            Self::TimedOut => "Docker didn't respond in time",
            Self::Other => "Containers couldn't be loaded",
        }
    }
    pub fn summary(self) -> &'static str {
        match self {
            Self::NotInstalled => {
                "The docker command wasn't found on this host's PATH. Install Docker Engine for this distribution, then retry."
            }
            Self::PermissionDenied => {
                "Your SSH user can't open the Docker socket. Add it to the docker group, then reconnect."
            }
            Self::DaemonUnavailable => {
                "The docker CLI is present, but it couldn't reach the daemon. Start the service, then retry."
            }
            Self::TimedOut => {
                "The host is reachable, but docker ps took too long. The daemon may be busy or hung."
            }
            Self::Other => "Docker returned an error while listing containers.",
        }
    }
    /// A command the user can run in a host shell to resolve the issue, if one applies.
    pub fn fix(self) -> Option<&'static str> {
        match self {
            Self::PermissionDenied => Some("sudo usermod -aG docker $USER"),
            Self::DaemonUnavailable => Some("sudo systemctl start docker"),
            Self::TimedOut => Some("sudo systemctl status docker"),
            Self::NotInstalled | Self::Other => None,
        }
    }
    /// Whether the raw remote output adds information beyond the title and summary.
    pub fn shows_output(self) -> bool {
        self != Self::NotInstalled
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn container_cpu_uses_one_decimal() {
        let cpu = |cpu: &str| {
            Container {
                cpu: cpu.into(),
                ..Default::default()
            }
            .cpu_label()
        };
        assert_eq!(cpu("1.30%"), "1.3%");
        assert_eq!(cpu("12.06%"), "12.1%");
        assert_eq!(cpu(""), "—");
    }
    #[test]
    fn docker_memory_units_support_real_percentages_and_sorting() {
        let memory = |value: &str| Container {
            memory: value.into(),
            ..Default::default()
        };
        let (used, limit) = memory("67.33MiB / 448MiB").memory_parts().unwrap();
        assert!((used / limit * 100.0 - 15.029).abs() < 0.001);
        assert!(
            memory("1 GiB / 2 GiB").memory_used_bytes()
                > memory("900MiB / 1GiB").memory_used_bytes()
        );
        assert_eq!(
            memory("1MB / 2GB").memory_parts(),
            Some((1_000_000.0, 2_000_000_000.0))
        );
        assert_eq!(memory("0B / 0B").memory_parts(), Some((0.0, 0.0)));
        for value in ["", "unknown", "NaN / 2GiB", "-1MiB / 2GiB", "1watts / 2GiB"] {
            assert!(memory(value).memory_parts().is_none(), "Accepted {value}");
        }
    }
    #[test]
    fn commands_reject_injection_and_options() {
        for s in ["", "-f", "x;rm -rf /", "$(id)", "name\nwhoami", "a/b"] {
            assert!(docker_shell(s).is_err());
        }
        assert!(
            logs_command(
                "good",
                &LogsOptions {
                    since: "$(id)".into(),
                    ..Default::default()
                }
            )
            .is_err()
        );
        assert!(
            logs_command(
                "good",
                &LogsOptions {
                    tail: 9000,
                    timestamps: true,
                    since: "2026-10-26T00:00:00Z".into(),
                    ..Default::default()
                }
            )
            .unwrap()
            .contains("--tail 5000 -t --since '2026-10-26T00:00:00Z'")
        );
    }
    #[test]
    fn metrics_cpu_and_linux_fields() {
        let m = parse_metrics("cpu 100 0 50 800 50 0 0 0 20 0", "cpu 130 0 60 850 60 0 0 0 25 0\n===METRICS_SEP===\nMem: 1000 400 200 0 400 600\n===METRICS_SEP===\nFilesystem 1B Used Avail Use% Mounted\n/dev/sda 2000 500 1500 25% /\n===METRICS_SEP===\n86460.5 2\n1.2 0.5 0.3 1/2 9\n===METRICS_SEP===\nserver\n4").unwrap();
        assert!((m.cpu - 40.0).abs() < 0.01);
        assert_eq!(m.mem.unwrap().pct, 40.0);
        assert_eq!(m.disk.unwrap().available, 1500.0);
        assert_eq!(m.cpus, 4);
        assert_eq!(m.load, [1.2, 0.5, 0.3]);
        assert_eq!(m.hostname, "server");
        assert!(parse_metrics("", "").is_err());
    }
    #[test]
    fn single_command_metrics_sample_splits_both_readings() {
        let second = "cpu 130 0 60 850 60 0 0 0 25 0\n===METRICS_SEP===\nMem: 1000 400 200 0 400 600\n===METRICS_SEP===\nFilesystem 1B Used Avail Use% Mounted\n/dev/sda 2000 500 1500 25% /\n===METRICS_SEP===\n86460.5 2\n1.2 0.5 0.3 1/2 9\n===METRICS_SEP===\nserver\n4";
        let text = format!("cpu 100 0 50 800 50 0 0 0 20 0\n{METRICS_SAMPLE}\n{second}");
        assert!((parse_metrics_sample(&text).unwrap().cpu - 40.0).abs() < 0.01);
        assert!(parse_metrics_sample(second).is_err());
        assert!(metrics_sample_command().contains(METRICS_SAMPLE));
    }
    #[test]
    fn hidden_polls_keep_stats_only_for_running_containers() {
        let container = |id: &str, state: &str, cpu: &str| Container {
            id: id.into(),
            state: state.into(),
            cpu: cpu.into(),
            memory: cpu.into(),
            ..Default::default()
        };
        let previous = [
            container("aaa", "running", "5%"),
            container("bbb", "running", "7%"),
        ];
        let mut current = [
            container("aaa", "running", ""),
            container("bbb", "exited", ""),
            container("ccc", "running", ""),
        ];
        carry_stats(&mut current, &previous);
        assert_eq!(current[0].cpu, "5%");
        assert_eq!(current[1].cpu, "");
        assert_eq!(current[2].cpu, "");
    }
    #[test]
    fn port_mappings_are_compact_and_deduplicated() {
        let ports = |ports: &str| {
            Container {
                ports: ports.into(),
                ..Default::default()
            }
            .port_mappings()
        };
        assert_eq!(
            ports("0.0.0.0:3000->3000/tcp, :::3000->3000/tcp, 5432/tcp"),
            ["3000→3000/tcp", "5432/tcp"]
        );
        assert_eq!(
            ports("127.0.0.1:9000->9000/tcp, [::]:53->53/udp"),
            ["127.0.0.1:9000→9000/tcp", "53→53/udp"]
        );
        assert!(ports("  ").is_empty());
    }
    #[test]
    fn docker_stats_match_by_name_and_ignore_malformed_data() {
        let c = parse_containers(
            "{\"ID\":\"abcdef123456\",\"Names\":\"web\",\"State\":\"running\"}\nnot json\n{\"ID\":\"--evil\"}",
            "{\"Name\":\"web\",\"CPUPerc\":\"4.2%\",\"MemUsage\":\"1MiB / 1GiB\"}",
        );
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].cpu, "4.2%");
        assert!(c[0].running());
    }
    #[test]
    fn docker_errors_are_classified_by_cause() {
        let cases = [
            (
                "Docker is not installed on this host.",
                DockerIssue::NotInstalled,
            ),
            (
                "bash: line 1: docker: command not found",
                DockerIssue::NotInstalled,
            ),
            (
                "permission denied while trying to connect to the Docker daemon socket at unix:///var/run/docker.sock",
                DockerIssue::PermissionDenied,
            ),
            (
                "Cannot connect to the Docker daemon at unix:///var/run/docker.sock. Is the docker daemon running?",
                DockerIssue::DaemonUnavailable,
            ),
            (
                "Remote command timed out: deadline has elapsed",
                DockerIssue::TimedOut,
            ),
            (
                "Error response from daemon: unexpected EOF",
                DockerIssue::Other,
            ),
            ("permission denied: /etc/shadow", DockerIssue::Other),
        ];
        for (error, issue) in cases {
            assert_eq!(DockerIssue::classify(error), issue, "{error}");
        }
        assert!(DockerIssue::Other.fix().is_none());
        assert!(!DockerIssue::NotInstalled.shows_output());
    }
}
