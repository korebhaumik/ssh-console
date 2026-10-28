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
    let parent = path.parent().context("Invalid storage path")?;
    fs::create_dir_all(parent)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(parent, fs::Permissions::from_mode(0o700))?;
    }
    // A unique, privately created temporary file avoids symlink/stale-file
    // hazards and is removed automatically if writing or replacement fails.
    let mut file = tempfile::Builder::new()
        .prefix(".console-")
        .tempfile_in(parent)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.as_file()
            .set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    file.write_all(data)?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|error| error.error)?;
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

/// Local credential storage is deliberately independent of macOS Keychain.
/// Files are not encrypted; `write_private` restricts access to the owner.
pub fn save_credentials(id: &str, credentials: Option<&Credentials>) -> Result<()> {
    save_credentials_at(&data_dir().join("credentials.json"), id, credentials)
}

pub fn load_credentials(id: &str) -> Result<Credentials> {
    load_credentials_at(&data_dir().join("credentials.json"), id)
}

fn read_credentials(path: &Path) -> Result<BTreeMap<String, Credentials>> {
    match fs::read(path) {
        Ok(raw) => serde_json::from_slice(&zeroize::Zeroizing::new(raw))
            .context("Could not parse local credentials file"),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(error) => Err(error).context("Could not read local credentials file"),
    }
}

fn load_credentials_at(path: &Path, id: &str) -> Result<Credentials> {
    Ok(read_credentials(path)?.remove(id).unwrap_or_default())
}

fn save_credentials_at(path: &Path, id: &str, credentials: Option<&Credentials>) -> Result<()> {
    let mut saved = read_credentials(path)?;
    if let Some(credentials) = credentials {
        saved.insert(id.to_owned(), credentials.clone());
    } else if saved.remove(id).is_none() {
        return Ok(());
    }
    let encoded = zeroize::Zeroizing::new(serde_json::to_vec_pretty(&saved)?);
    write_private(path, &encoded).context("Could not save local credentials file")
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
    fn local_credentials_roundtrip_update_and_delete_are_profile_scoped() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data/credentials.json");
        assert!(
            load_credentials_at(&path, "missing")
                .unwrap()
                .password
                .is_empty()
        );
        save_credentials_at(&path, "missing", None).unwrap();
        assert!(
            !path.exists(),
            "Disabling caching should not create a credential file"
        );
        let password = Credentials {
            password: "fixture-password".into(),
            private_key: String::new(),
            passphrase: String::new(),
        };
        let key = Credentials {
            private_key: "fixture-private-key".into(),
            passphrase: "fixture-passphrase".into(),
            password: String::new(),
        };
        save_credentials_at(&path, "password-profile", Some(&password)).unwrap();
        save_credentials_at(&path, "key-profile", Some(&key)).unwrap();
        assert_eq!(
            load_credentials_at(&path, "password-profile")
                .unwrap()
                .password,
            password.password
        );
        let restored = load_credentials_at(&path, "key-profile").unwrap();
        assert_eq!(restored.private_key, key.private_key);
        assert_eq!(restored.passphrase, key.passphrase);
        let updated = Credentials {
            password: "updated-password".into(),
            private_key: String::new(),
            passphrase: String::new(),
        };
        save_credentials_at(&path, "password-profile", Some(&updated)).unwrap();
        assert_eq!(
            load_credentials_at(&path, "password-profile")
                .unwrap()
                .password,
            updated.password
        );
        save_credentials_at(&path, "password-profile", None).unwrap();
        assert!(
            load_credentials_at(&path, "password-profile")
                .unwrap()
                .password
                .is_empty()
        );
        assert_eq!(
            load_credentials_at(&path, "key-profile")
                .unwrap()
                .private_key,
            key.private_key
        );
        save_credentials_at(&path, "key-profile", None).unwrap();
        assert!(read_credentials(&path).unwrap().is_empty());
        assert!(!fs::read_to_string(&path).unwrap().contains("fixture-"));
    }

    #[test]
    fn corrupt_credentials_are_reported_and_preserved() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("credentials.json");
        let broken = b"{ invalid json";
        fs::write(&path, broken).unwrap();
        assert!(load_credentials_at(&path, "profile").is_err());
        assert!(save_credentials_at(&path, "profile", Some(&Credentials::default())).is_err());
        assert!(save_credentials_at(&path, "profile", None).is_err());
        assert_eq!(fs::read(&path).unwrap(), broken);
        assert!(load_credentials_at(dir.path(), "profile").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn private_writes_enforce_permissions_and_ignore_stale_symlinks() {
        use std::os::unix::{fs::PermissionsExt, fs::symlink};
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        fs::create_dir(&data).unwrap();
        let path = data.join("credentials.json");
        let decoy = dir.path().join("untouched.txt");
        fs::write(&decoy, b"unchanged").unwrap();
        symlink(&decoy, path.with_extension("tmp")).unwrap();
        fs::write(&path, b"{}").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        fs::set_permissions(&data, fs::Permissions::from_mode(0o755)).unwrap();
        // Replace a valid but overly permissive file, tightening both file and directory.
        save_credentials_at(
            &path,
            "profile",
            Some(&Credentials {
                password: "synthetic".into(),
                private_key: String::new(),
                passphrase: String::new(),
            }),
        )
        .unwrap();
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(
            fs::metadata(&data).unwrap().permissions().mode() & 0o777,
            0o700
        );
        assert_eq!(fs::read(&decoy).unwrap(), b"unchanged");
        assert!(!fs::read_dir(&data).unwrap().any(|entry| {
            entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".console-")
        }));
    }

    #[test]
    fn failed_atomic_replacement_cleans_up_private_temporary_files() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("occupied");
        fs::create_dir(&target).unwrap();
        assert!(write_private(&target, b"synthetic-secret").is_err());
        assert!(target.is_dir());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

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
