//! Deterministic scenes shared by UI tests and the optional screenshot build.
use super::*;

impl Console {
    pub(super) fn qa_scene(&mut self, ctx: &egui::Context, scene: &str) {
        let scene = scene.strip_suffix("-menu").unwrap_or(scene);
        ctx.set_theme(if scene.ends_with("light") {
            egui::ThemePreference::Light
        } else {
            egui::ThemePreference::Dark
        });
        let scene = scene.strip_suffix("-light").unwrap_or(scene);
        let scene = if matches!(scene, "logs-tail" | "logs-time") {
            "logs"
        } else {
            scene
        };
        let scenario = scene;
        let scene = match scene {
            "telemetry-loading"
            | "telemetry-loading-compact"
            | "processes-loading"
            | "security-loading"
            | "telemetry-error"
            | "shell-loading" => "workspace",
            "docker-loading"
            | "docker-refreshing"
            | "action-loading"
            | "docker-error-missing"
            | "docker-error-permission"
            | "docker-error-daemon"
            | "docker-error-other" => "docker",
            "table-loading" => "table",
            "inspect-loading" => "inspect",
            "logs-loading" | "logs-refreshing" => "logs",
            scene => scene,
        };
        let expanded_logs = scene == "logs-expanded";
        let scene = if expanded_logs { "logs" } else { scene };
        if scene.starts_with("login-reference") || scene == "login-appearance" {
            let now = chrono::Utc::now().timestamp_millis();
            self.profiles = [
                ("vultr-vm", "139.180.185.2", 22, "root", "password", 0),
                ("prod-worker-01", "10.24.0.142", 2222, "ubuntu", "key", 2),
                ("edge-gateway", "172.105.48.91", 22, "admin", "key", 5),
            ]
            .into_iter()
            .map(|(name, host, port, username, auth_mode, days)| Profile {
                id: format!("qa-{name}"),
                name: name.into(),
                host: host.into(),
                port,
                username: username.into(),
                auth_mode: auth_mode.into(),
                save_credentials: false,
                updated_at: now - days * 86_400_000,
            })
            .collect();
            self.apply_profile(self.profiles[0].clone());
            self.form.credentials.password = "preview-only".into();
            self.form.key = scene == "login-reference-key";
            return;
        }
        if scene == "profiles" {
            self.form.host = "192.0.2.10".into();
            self.form.username = "ubuntu".into();
            self.form.label = "Production".into();
            self.form.selected = "qa-production".into();
            self.profiles = vec![Profile {
                id: "qa-production".into(),
                name: "Production".into(),
                host: "192.0.2.10".into(),
                port: 22,
                username: "ubuntu".into(),
                auth_mode: "password".into(),
                save_credentials: false,
                updated_at: 0,
            }];
            return;
        }
        if scene == "error" {
            self.error = Some(
                "Authentication failed. Check your username and credentials, then try again."
                    .into(),
            );
            return;
        }
        if scene == "connecting" {
            self.phase = Phase::Connecting;
            return;
        }
        if scene.starts_with("login") {
            return;
        }
        if scene == "key" || scene == "key-filled" || scene == "key-revealed" {
            self.form.key = true;
            if scene != "key" {
                // Synthetic placeholder text, never real key material.
                self.form.credentials.private_key = format!(
                    "-----BEGIN OPENSSH PRIVATE KEY-----\n{}\n-----END OPENSSH PRIVATE KEY-----\n",
                    ["QA-FIXTURE-NOT-A-REAL-KEY-0123456789abcdefghijklmnopqrstuvwxyz"; 6]
                        .join("\n")
                );
                self.form.reveal_key = scene == "key-revealed";
            }
            return;
        }
        self.phase = Phase::Connected;
        self.connection = "root@production-vm".into();
        self.new_terminal(None);
        self.terminals[0].feed(b"\x1b[1;32mroot@production-vm\x1b[0m:~# docker ps\r\nCONTAINER ID   IMAGE               STATUS          NAMES\r\nabc123def456   nginx:alpine        Up 2 hours      web-proxy\r\ndef456abc123   postgres:16         Up 2 hours      database\r\n\r\n\x1b[1;32mroot@production-vm\x1b[0m:~# ", None);
        self.metrics = Some(Metrics {
            cpu: 24.8,
            cpus: 4,
            mem: Some(Usage {
                total: 8589934592.0,
                used: 2147483648.0,
                available: 6442450944.0,
                pct: 25.0,
            }),
            disk: Some(Usage {
                total: 100000000000.0,
                used: 20000000000.0,
                available: 80000000000.0,
                pct: 20.0,
            }),
            uptime: 185400,
            load: [0.82, 0.63, 0.44],
            hostname: "production-vm".into(),
        });
        self.cpu_history = (0..40)
            .map(|i| 20.0 + (i as f64 / 3.0).sin() * 8.0)
            .collect();
        self.net_history = (0..40)
            .map(|i| {
                let wave = (i as f64 / 4.0).sin();
                (1.1e6 + wave * 3.0e5, 4.6e5 + wave * 1.4e5)
            })
            .collect();
        self.host_details = Some((parse_host_details("===HOST:system===\nLinux 6.8\nUbuntu 24.04.1 LTS\n===HOST:memory===\nCached: 131072 kB\nSwapTotal: 0 kB\nSwapFree: 0 kB\n===HOST:disk===\n/dev/vda1 ext4 24012390 15392000 8620390 64% /\n/dev/vda1 100 18 82 18% /\n===HOST:network===\neth0 00000000 1\n===HOST:counters===\neth0: 48200000000 0 0 0 0 0 0 0 112900000000 0\n===HOST:sockets===\ntcp LISTEN 0 128 0.0.0.0:22 0.0.0.0:* users:((\"sshd\",pid=1,fd=3))\ntcp LISTEN 0 128 *:443 *:* users:((\"ghosttube\",pid=2,fd=4))\ntcp LISTEN 0 128 127.0.0.1:8080 *:* users:((\"docker-proxy\",pid=3,fd=5))\nudp UNCONN 0 0 127.0.0.53:53 *:* users:((\"systemd-resolve\",pid=4,fd=6))\n===HOST:processes===\n812 root 1.8 72600 dockerd\n993 root 0.7 68946 ghosttube\n1 root 0.3 12400 systemd\n19402 root 0.1 6200 sshd\n===HOST:firewall===\nStatus: active\n===HOST:fail2ban===\nNumber of jail: 1\nJail list: sshd\n").unwrap(), std::time::Instant::now()));
        let network = self
            .host_details
            .as_mut()
            .unwrap()
            .0
            .network
            .as_mut()
            .unwrap();
        network.rx_rate = Some(1_390_000.0);
        network.tx_rate = Some(578_000.0);
        self.ssh_details = SshDetails {
            cipher: "chacha20-poly1305@openssh.com".into(),
            fingerprint: "SHA256:qa-preview-fingerprint-only".into(),
        };
        if scene.starts_with("workspace-reference") {
            self.connection = "root@139.180.185.2".into();
            self.form.label = "vultr".into();
            self.metrics = Some(Metrics {
                cpu: 2.8,
                cpus: 1,
                uptime: (42 * 24 + 7) * 3600,
                load: [2.58, 2.10, 1.08],
                hostname: "vultr-tokyo-1".into(),
                mem: Some(Usage {
                    total: 955.7 * 1048576.0,
                    used: 657.0 * 1048576.0,
                    available: 298.0 * 1048576.0,
                    pct: 68.7,
                }),
                disk: Some(Usage {
                    total: 22.9e9,
                    used: 14.7e9,
                    available: 7.2e9,
                    pct: 64.1,
                }),
            });
            self.cpu_history = (0..40).map(|i| 2.0 + ((i * 7 % 11) as f64) * 3.5).collect();
            self.terminals.clear();
            self.terminal_sequence = 0;
            self.new_terminal(None);
            self.terminals[0].feed(b"\x1b[38;2;52;211;153mroot@vultr\x1b[0m : \x1b[38;2;96;165;250m~\x1b[0m # uptime && uname -sr\r\n 22:08:09 up 42 days, 7:14, 1 user, load average: 2.58, 2.10, 1.08\r\n Linux 6.8.0-45-generic\r\n\r\n\x1b[38;2;52;211;153mroot@vultr\x1b[0m:~# ",None);
            self.radar_tab = if scene.ends_with("processes") {
                workspace::RadarTab::Processes
            } else if scene.ends_with("security") {
                workspace::RadarTab::Security
            } else {
                workspace::RadarTab::Network
            };
        }
        let containers = vec![
            Container {
                id: "abc123def456".into(),
                name: "web-proxy".into(),
                image: "nginx:alpine".into(),
                status: "Up 2 hours".into(),
                state: "running".into(),
                ports: "0.0.0.0:8080->80/tcp".into(),
                cpu: "2.1%".into(),
                memory: "16 MiB / 8 GiB".into(),
            },
            Container {
                id: "def456abc123".into(),
                name: "database".into(),
                image: "postgres:16".into(),
                status: "Up 2 hours".into(),
                state: "running".into(),
                ports: "5432/tcp".into(),
                cpu: "8.4%".into(),
                memory: "234 MiB / 8 GiB".into(),
            },
            Container {
                id: "abc789def012".into(),
                name: "api-service".into(),
                image: "node:22-alpine".into(),
                status: "Up 45 minutes".into(),
                state: "running".into(),
                ports: "0.0.0.0:3000->3000/tcp".into(),
                cpu: "1.3%".into(),
                memory: "84 MiB / 8 GiB".into(),
            },
        ];
        let reference = matches!(
            scene,
            "docker-reference" | "table-reference" | "logs-reference"
        );
        let containers = if reference {
            self.connection = "root@139.180.185.2".into();
            self.metrics.as_mut().unwrap().uptime = (41 * 24 + 23) * 3600;
            self.metrics.as_mut().unwrap().load = [0.0; 3];
            vec![Container {
                id: "7038eb8cfaa3".into(),
                name: "ghosttube".into(),
                image: "korebhaumik/ghosttube:2026-10-11-19-31-27c8bb57".into(),
                status: "Up 12 days (healthy)".into(),
                state: "running".into(),
                ports: String::new(),
                cpu: "0.01%".into(),
                memory: "67.33MiB / 448MiB".into(),
            }]
        } else {
            if scene.starts_with("workspace-reference") {
                containers.into_iter().take(1).collect()
            } else {
                containers
            }
        };
        self.containers = Some(Ok(containers.clone().into()));
        self.docker_updated = Some(std::time::Instant::now());
        if scene == "logs-reference" {
            self.docker_view = true;
            self.select_container(containers[0].clone(), false);
            self.inspect.insert(containers[0].id.clone(),Ok(serde_json::json!({"Id":containers[0].id,"Config":{"Image":containers[0].image,"Cmd":["/app/ghosttube"]}})));
            self.logs.as_mut().unwrap().qa_reference();
            return;
        }

        if scene.starts_with("split") {
            self.set_layout(Layout::Columns);
            self.terminals[1].feed(b"\x1b[32mroot@production-vm\x1b[0m:~# uptime\r\n 10:23:41 up 2 days, 3:30, 1 user, load average: 0.82, 0.63, 0.44\r\n\r\nroot@production-vm:~# ", None);
        }
        if [
            "docker",
            "table",
            "logs",
            "inspect",
            "docker-reference",
            "table-reference",
        ]
        .contains(&scene)
        {
            self.docker_view = true;
        }
        if scene == "table" || scene == "table-reference" {
            self.table = true;
        }
        if scene == "logs" || scene == "inspect" {
            self.select_container(containers[0].clone(), scene == "inspect");
            self.inspect.insert(containers[0].id.clone(), Ok(serde_json::json!({"Id":"abc123def456", "Created":"2026-10-25T10:00:00Z", "Image":"sha256:9e01d42f", "Config":{"Image":"nginx:alpine", "Cmd":["nginx", "-g", "daemon off;"], "Entrypoint":["/docker-entrypoint.sh"], "Env":["PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin", "NGINX_VERSION=1.27.5", "PORT=80"]}, "Mounts":[{"Type":"bind", "Source":"/srv/nginx.conf", "Destination":"/etc/nginx/nginx.conf", "RW":false}], "NetworkSettings":{"Networks":{"bridge":{"IPAddress":"172.17.0.2", "Gateway":"172.17.0.1", "MacAddress":"02:42:ac:11:00:02"}}}})));
            self.logs.as_mut().unwrap().receive(Ok((0..30).map(|i| format!("2026-10-26T10:00:{i:02}.000Z {{\"level\":\"{}\",\"msg\":\"{}\",\"request_id\":{}}}\n", if i % 7 == 0 { "warn" } else { "info" }, if i % 7 == 0 { "Retrying upstream request" } else { "GET /health 200 OK" }, 1000 + i)).collect()));
            if expanded_logs {
                self.logs.as_mut().unwrap().qa_expanded();
            }
        }
        match scenario {
            "telemetry-loading"
            | "telemetry-loading-compact"
            | "processes-loading"
            | "security-loading"
            | "telemetry-error" => {
                self.telemetry_popup = scenario == "telemetry-loading-compact";
                self.metrics = None;
                self.host_details = None;
                self.cpu_history.clear();
                self.ssh_details = SshDetails::default();
                self.radar_tab = match scenario {
                    "processes-loading" => workspace::RadarTab::Processes,
                    "security-loading" => workspace::RadarTab::Security,
                    _ => workspace::RadarTab::Network,
                };
                if scenario == "telemetry-error" {
                    self.metrics_error = Some("Host metrics could not be read".into());
                    self.host_details_error = Some("Host snapshot could not be read".into());
                }
            }
            "docker-loading" | "table-loading" => self.containers = None,
            "docker-error-missing" => {
                self.containers = Some(Err("Docker is not installed on this host.".into()));
            }
            "docker-error-permission" => {
                self.containers = Some(Err("permission denied while trying to connect to the Docker daemon socket at unix:///var/run/docker.sock: Get \"http://%2Fvar%2Frun%2Fdocker.sock/v1.47/containers/json\": dial unix /var/run/docker.sock: connect: permission denied".into()));
            }
            "docker-error-daemon" => {
                self.containers = Some(Err("Cannot connect to the Docker daemon at unix:///var/run/docker.sock. Is the docker daemon running?".into()));
            }
            "docker-error-other" => {
                self.containers = Some(Err("Error response from daemon: client version 1.47 is too new. Maximum supported API version is 1.41".into()));
            }
            "docker-refreshing" => self.docker_refreshing = true,
            "action-loading" => {
                self.actions.insert(containers[0].id.clone());
            }
            "inspect-loading" => {
                self.inspect.remove(&containers[0].id);
            }
            "logs-loading" | "logs-refreshing" => self
                .logs
                .as_mut()
                .unwrap()
                .qa_loading(scenario == "logs-loading"),
            "shell-loading" => {
                self.terminals.clear();
                self.new_terminal(None);
                self.terminals[0].qa_opening();
            }
            _ => {}
        }
    }
}
