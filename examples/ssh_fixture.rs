//! Interactive loopback fixture for manual native-app checks. Never use in production.
#[path = "../tests/support/server.rs"]
mod server;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("host");
    let status = std::process::Command::new("/usr/bin/ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-f"])
        .arg(&path)
        .status()?;
    anyhow::ensure!(status.success(), "ssh-keygen failed");
    let (port, _, task) = server::start(&std::fs::read_to_string(path)?).await?;
    println!(
        "Local test fixture: host=127.0.0.1 port={port} user=tester password=fixture-password"
    );
    println!("This is a protocol fixture with synthetic Linux/Docker data; it echoes shell input.");
    task.await?;
    Ok(())
}
