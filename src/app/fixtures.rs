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
        if scene == "key" {
            self.form.key = true;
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
        self.mem_history = (0..40).map(|i| 24.0 + i as f64 / 40.0).collect();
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
        self.containers = Some(Ok(containers.clone().into()));
        if scene.starts_with("split") {
            self.set_layout(Layout::Columns);
            self.terminals[1].feed(b"\x1b[32mroot@production-vm\x1b[0m:~# uptime\r\n 10:23:41 up 2 days, 3:30, 1 user, load average: 0.82, 0.63, 0.44\r\n\r\nroot@production-vm:~# ", None);
        }
        if ["docker", "table", "logs", "inspect"].contains(&scene) {
            self.docker_view = true;
        }
        if scene == "table" {
            self.table = true;
        }
        if scene == "logs" || scene == "inspect" {
            self.select_container(containers[0].clone(), scene == "inspect");
            self.inspect.insert(containers[0].id.clone(), Ok(serde_json::json!({"Id":"abc123def456", "Created":"2026-10-25T10:00:00Z", "Image":"sha256:9e01d42f", "Config":{"Image":"nginx:alpine", "Cmd":["nginx", "-g", "daemon off;"], "Entrypoint":["/docker-entrypoint.sh"], "Env":["PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin", "NGINX_VERSION=1.27.5", "PORT=80"]}, "Mounts":[{"Type":"bind", "Source":"/srv/nginx.conf", "Destination":"/etc/nginx/nginx.conf", "RW":false}], "NetworkSettings":{"Networks":{"bridge":{"IPAddress":"172.17.0.2", "Gateway":"172.17.0.1", "MacAddress":"02:42:ac:11:00:02"}}}})));
            self.logs.as_mut().unwrap().receive(Ok((0..30).map(|i| format!("2026-10-26T10:00:{i:02}.000Z {{\"level\":\"{}\",\"msg\":\"{}\",\"request_id\":{}}}\n", if i % 7 == 0 { "warn" } else { "info" }, if i % 7 == 0 { "Retrying upstream request" } else { "GET /health 200 OK" }, 1000 + i)).collect()));
        }
    }
}
