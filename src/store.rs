use crate::model::{Credentials, Profile};
use anyhow::{Context, Result, bail};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

pub fn data_dir() -> PathBuf {
    directories::ProjectDirs::from("com", "kore", "ssh-console")
        .expect("macOS user data directory unavailable")
        .data_local_dir()
        .to_path_buf()
}

pub fn write_private(path: &Path, data: &[u8]) -> Result<()> {
    use std::io::Write;
    fs::create_dir_all(path.parent().context("Invalid storage path")?)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path.parent().unwrap(), fs::Permissions::from_mode(0o700))?;
    }
    let tmp = path.with_extension("tmp");
    let mut opts = fs::OpenOptions::new();
    opts.create(true).truncate(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file = opts.open(&tmp)?;
    file.write_all(data)?;
    file.sync_all()?;
    fs::rename(tmp, path)?;
    Ok(())
}

pub fn load_profiles() -> Result<Vec<Profile>> {
    let path = data_dir().join("profiles.json");
    if !path.exists() {
        return Ok(vec![]);
    }
    let mut profiles: Vec<Profile> = serde_json::from_slice(&fs::read(path)?)?;
    profiles.sort_by_key(|p| std::cmp::Reverse(p.updated_at));
    Ok(profiles)
}
pub fn save_profiles(profiles: &[Profile]) -> Result<()> {
    write_private(
        &data_dir().join("profiles.json"),
        &serde_json::to_vec_pretty(profiles)?,
    )
}

const SERVICE: &str = "com.kore.ssh-console.credentials";

#[cfg(target_os = "macos")]
pub fn save_credentials(id: &str, credentials: Option<&Credentials>) -> Result<()> {
    use security_framework::passwords::{delete_generic_password, set_generic_password};
    if let Some(credentials) = credentials {
        let data = zeroize::Zeroizing::new(serde_json::to_vec(credentials)?);
        set_generic_password(SERVICE, id, &data)
            .context("Could not save credentials to macOS Keychain")?;
    } else if let Err(err) = delete_generic_password(SERVICE, id)
        && err.code() != -25300
    {
        return Err(err.into());
    }
    Ok(())
}
#[cfg(target_os = "macos")]
pub fn load_credentials(id: &str) -> Result<Credentials> {
    match security_framework::passwords::get_generic_password(SERVICE, id) {
        Ok(data) => Ok(serde_json::from_slice(&zeroize::Zeroizing::new(data))?),
        Err(err) if err.code() == -25300 => Ok(Credentials::default()),
        Err(err) => Err(err).context("Could not read credentials from macOS Keychain"),
    }
}

#[cfg(not(target_os = "macos"))]
pub fn save_credentials(_: &str, credentials: Option<&Credentials>) -> Result<()> {
    if credentials.is_some() {
        bail!("Credential caching requires macOS Keychain");
    }
    Ok(())
}
#[cfg(not(target_os = "macos"))]
pub fn load_credentials(_: &str) -> Result<Credentials> {
    Ok(Credentials::default())
}

/// Accepts the browser application's `ssh_saved_profiles` JSON export.
pub fn import_profiles(raw: &str, profiles: &mut Vec<Profile>) -> Result<usize> {
    let values: Vec<serde_json::Value> = serde_json::from_str(raw)?;
    let count = values.len();
    for value in values {
        let mut profile: Profile = serde_json::from_value(value.clone())?;
        if profile.host.trim().is_empty() || profile.username.trim().is_empty() {
            bail!("Profile requires host and user");
        }
        if profile.id.is_empty() {
            profile.id = format!(
                "profile_{}_{}",
                chrono::Utc::now().timestamp_millis(),
                profiles.len()
            );
        }
        if profile.port == 0 {
            profile.port = 22;
        }
        let credentials: Credentials = serde_json::from_value(value)?;
        save_credentials(
            &profile.id,
            profile.save_credentials.then_some(&credentials),
        )?;
        profiles.retain(|p| p.id != profile.id);
        profiles.push(profile);
    }
    profiles.sort_by_key(|p| std::cmp::Reverse(p.updated_at));
    save_profiles(profiles)?;
    Ok(count)
}

/// Trust on first use. Changed server keys are rejected before authentication.
pub fn verify_host(path: &Path, host: &str, fingerprint: &str) -> Result<()> {
    let mut keys: BTreeMap<String, String> = if path.exists() {
        serde_json::from_slice(&fs::read(path)?)?
    } else {
        BTreeMap::new()
    };
    if let Some(expected) = keys.get(host) {
        if expected != fingerprint {
            bail!(
                "SSH host key changed for {host}. Expected {expected}, received {fingerprint}. Verify the server before removing its entry from {}.",
                path.display()
            );
        }
    } else {
        keys.insert(host.to_string(), fingerprint.to_string());
        write_private(path, &serde_json::to_vec_pretty(&keys)?)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn host_key_is_pinned_and_changes_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.json");
        verify_host(&path, "host:22", "SHA256:first").unwrap();
        verify_host(&path, "host:22", "SHA256:first").unwrap();
        assert!(verify_host(&path, "host:22", "SHA256:changed").is_err());
        verify_host(&path, "host:2222", "SHA256:another").unwrap();
    }
    #[test]
    fn profile_serialization_never_contains_credentials() {
        let p = Profile {
            host: "host".into(),
            save_credentials: true,
            ..Default::default()
        };
        let json = serde_json::to_string(&p).unwrap();
        for field in ["password", "privateKey", "passphrase"] {
            assert!(!json.contains(field));
        }
    }
}
