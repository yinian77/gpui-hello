use std::path::PathBuf;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use serde::{Deserialize, Serialize};

const FILE_NAME: &str = "credentials.json";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Credentials {
    pub username: String,
    pub password: String,
}

#[derive(Serialize, Deserialize)]
struct EncryptedFile {
    version: u32,
    data: String,
}

/// 用 Windows DPAPI 加密：密钥由当前用户账户管理，同一用户才能解密。
#[cfg(target_os = "windows")]
fn protect(plain: &[u8]) -> Result<Vec<u8>, String> {
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::Security::Cryptography::{
        CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB, CryptProtectData,
    };

    let input = CRYPT_INTEGER_BLOB {
        cbData: plain.len() as u32,
        pbData: plain.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();

    unsafe {
        CryptProtectData(
            &input,
            windows::core::PCWSTR::from_raw(std::ptr::null()),
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
        .map_err(|err| format!("DPAPI 加密失败: {err}"))?;
    }

    let bytes = unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize) }.to_vec();
    unsafe {
        LocalFree(Some(HLOCAL(output.pbData as *mut std::ffi::c_void)));
    }
    Ok(bytes)
}

#[cfg(target_os = "windows")]
fn unprotect(encrypted: &[u8]) -> Result<Vec<u8>, String> {
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::Security::Cryptography::{
        CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB, CryptUnprotectData,
    };

    let input = CRYPT_INTEGER_BLOB {
        cbData: encrypted.len() as u32,
        pbData: encrypted.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();

    unsafe {
        CryptUnprotectData(
            &input,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
        .map_err(|err| format!("DPAPI 解密失败: {err}"))?;
    }

    let bytes = unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize) }.to_vec();
    unsafe {
        LocalFree(Some(HLOCAL(output.pbData as *mut std::ffi::c_void)));
    }
    Ok(bytes)
}

#[cfg(not(target_os = "windows"))]
fn protect(plain: &[u8]) -> Result<Vec<u8>, String> {
    Ok(plain.to_vec())
}

#[cfg(not(target_os = "windows"))]
fn unprotect(encrypted: &[u8]) -> Result<Vec<u8>, String> {
    Ok(encrypted.to_vec())
}

fn candidate_dirs() -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    if let Some(config) = dirs::config_dir() {
        candidates.push(config.join(crate::app::APP_NAME));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.join(crate::app::APP_NAME));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join(crate::app::APP_NAME));
    }

    candidates
}

/// 依次尝试：用户配置目录 -> 程序所在目录 -> 当前工作目录，选第一个真正可写的。
fn writable_dir() -> Result<PathBuf, String> {
    let mut failures = Vec::new();

    for dir in candidate_dirs() {
        match std::fs::create_dir_all(&dir) {
            Ok(()) => {
                let probe = dir.join(".write_probe");
                if std::fs::write(&probe, b"").is_ok() {
                    let _ = std::fs::remove_file(&probe);
                    return Ok(dir);
                }
                failures.push(format!("{}（不可写）", dir.display()));
            }
            Err(err) => failures.push(format!("{}（{err}）", dir.display())),
        }
    }

    Err(format!(
        "找不到可写的登录信息存储目录，已尝试：{}",
        failures.join("、")
    ))
}

pub(crate) fn load() -> Option<Credentials> {
    for dir in candidate_dirs() {
        let Ok(text) = std::fs::read_to_string(dir.join(FILE_NAME)) else {
            continue;
        };

        if let Ok(file) = serde_json::from_str::<EncryptedFile>(&text) {
            if file.version == 1 {
                if let Ok(encrypted) = BASE64.decode(file.data) {
                    if let Ok(plain) = unprotect(&encrypted) {
                        if let Ok(credentials) = serde_json::from_slice(&plain) {
                            return Some(credentials);
                        }
                    }
                }
            }
            continue;
        }

        // 兼容升级前写入的明文文件
        if let Ok(credentials) = serde_json::from_str(&text) {
            return Some(credentials);
        }
    }
    None
}

pub(crate) fn save(credentials: &Credentials) -> Result<(), String> {
    let plain = serde_json::to_vec(credentials)
        .map_err(|err| format!("序列化登录信息失败: {err}"))?;
    let file = EncryptedFile {
        version: 1,
        data: BASE64.encode(protect(&plain)?),
    };
    let json = serde_json::to_string_pretty(&file)
        .map_err(|err| format!("序列化登录信息失败: {err}"))?;

    let dir = writable_dir()?;
    std::fs::write(dir.join(FILE_NAME), json).map_err(|err| format!("写入登录信息失败: {err}"))
}

pub(crate) fn clear() {
    for dir in candidate_dirs() {
        let _ = std::fs::remove_file(dir.join(FILE_NAME));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn dpapi_roundtrip() {
        let plain = b"hello \xe4\xbd\xa0\xe5\xa5\xbd";
        let encrypted = super::protect(plain).expect("protect failed");
        assert_ne!(encrypted, plain);
        assert_eq!(super::unprotect(&encrypted).expect("unprotect failed"), plain);
    }
}
