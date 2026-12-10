//! The bot kept with DPAPI: `telegram.bin` in `%APPDATA%\Vitals` opens only for this Windows user on this PC; and the
//! sending to it through the `curl` that ships with Windows. The token never stands on a command line, where any
//! process could read it: it goes in a curl config file in `%APPDATA%\Vitals`, removed after the call, and the message
//! in a UTF-8 file next to it (curl's arguments mangle Cyrillic, the brief §5 warns).
#![allow(
    unsafe_code,
    reason = "CryptProtectData and CryptUnprotectData live in this file"
)]

use std::path::Path;
use std::time::Duration;

use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Cryptography::{
    CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
};
use windows::core::PCWSTR;

use vitals_core::alerts::telegram::{Bot, SendError, is_accepted};

const BOT_FILE: &str = "telegram.bin";
const CONFIG_FILE: &str = "telegram-request.cfg";
const BODY_FILE: &str = "telegram-body.json";
const DEADLINE: Duration = Duration::from_secs(30);

/// The bytes DPAPI hands back, freed with `LocalFree`.
fn take(blob: CRYPT_INTEGER_BLOB) -> Vec<u8> {
    if blob.pbData.is_null() {
        return Vec::new();
    }
    // SAFETY: DPAPI wrote `cbData` bytes at `pbData`; they are copied before the memory is freed once.
    let bytes = unsafe {
        std::slice::from_raw_parts(blob.pbData, usize::try_from(blob.cbData).unwrap_or(0)).to_vec()
    };
    // SAFETY: the buffer was allocated by DPAPI with LocalAlloc and is freed once, here.
    let _ = unsafe { LocalFree(Some(HLOCAL(blob.pbData.cast()))) };
    bytes
}

fn protect(plain: &[u8]) -> Option<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(plain.len()).ok()?,
        pbData: plain.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    // SAFETY: `input` points at `plain`, which DPAPI only reads; `output` is a valid out structure.
    unsafe {
        CryptProtectData(
            &raw const input,
            PCWSTR::null(),
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &raw mut output,
        )
    }
    .ok()?;
    Some(take(output))
}

fn unprotect(sealed: &[u8]) -> Option<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(sealed.len()).ok()?,
        pbData: sealed.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    // SAFETY: as in `protect`; no description is asked back.
    unsafe {
        CryptUnprotectData(
            &raw const input,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &raw mut output,
        )
    }
    .ok()?;
    Some(take(output))
}

pub fn save_bot(data_dir: &Path, bot: &Bot) -> std::io::Result<()> {
    let plain = serde_json::to_vec(bot)?;
    let sealed =
        protect(&plain).ok_or_else(|| std::io::Error::other("DPAPI did not seal the bot"))?;
    std::fs::write(data_dir.join(BOT_FILE), sealed)
}

pub fn load_bot(data_dir: &Path) -> Option<Bot> {
    let sealed = std::fs::read(data_dir.join(BOT_FILE)).ok()?;
    serde_json::from_slice(&unprotect(&sealed)?).ok()
}

pub fn forget_bot(data_dir: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(data_dir.join(BOT_FILE)) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

fn config_text(bot: &Bot, body: &Path) -> String {
    // Forward slashes: a backslash in a quoted curl config value starts an escape
    let body = body.display().to_string().replace('\\', "/");
    format!(
        "url = \"https://api.telegram.org/bot{}/sendMessage\"\nheader = \"Content-Type: application/json; charset=utf-8\"\ndata-binary = \"@{body}\"\nsilent\nmax-time = 20\n",
        bot.token
    )
}

pub fn send(bot: &Bot, text: &str, work_dir: &Path) -> Result<(), SendError> {
    let unreachable = |error: std::io::Error| SendError::Unreachable(error.to_string());
    let body_path = work_dir.join(BODY_FILE);
    let config_path = work_dir.join(CONFIG_FILE);
    let body = serde_json::json!({ "chat_id": bot.chat_id, "text": text }).to_string();
    std::fs::write(&body_path, body).map_err(unreachable)?;
    std::fs::write(&config_path, config_text(bot, &body_path)).map_err(unreachable)?;
    let config = config_path.display().to_string();
    let outcome = crate::process::output("curl", &["--config", &config], DEADLINE);
    let _ = std::fs::remove_file(&config_path);
    let _ = std::fs::remove_file(&body_path);
    let done = outcome.map_err(|error| SendError::Unreachable(error.to_string()))?;
    if is_accepted(&done.stdout) {
        Ok(())
    } else if done.stdout.trim().is_empty() {
        Err(SendError::Unreachable(format!(
            "curl exited with {}",
            done.code
        )))
    } else {
        Err(SendError::Refused)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bot_seals_and_opens_for_this_user_only_as_itself() {
        let dir = tempfile::tempdir().unwrap();
        let bot = Bot::new("123:abc", "456").unwrap();
        save_bot(dir.path(), &bot).unwrap();
        let sealed = std::fs::read(dir.path().join(BOT_FILE)).unwrap();
        assert!(!String::from_utf8_lossy(&sealed).contains("123:abc"));
        assert_eq!(load_bot(dir.path()), Some(bot));
        forget_bot(dir.path()).unwrap();
        assert_eq!(load_bot(dir.path()), None);
        forget_bot(dir.path()).unwrap();
    }

    #[test]
    fn the_config_names_the_body_with_forward_slashes() {
        let bot = Bot::new("1:x", "2").unwrap();
        let text = config_text(
            &bot,
            Path::new(r"C:\Users\someone\AppData\Roaming\Vitals\telegram-body.json"),
        );
        assert!(text.contains(
            r#"data-binary = "@C:/Users/someone/AppData/Roaming/Vitals/telegram-body.json""#
        ));
        assert!(text.contains("/bot1:x/sendMessage"));
    }
}
