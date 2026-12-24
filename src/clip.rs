use crate::io::{CliInputOutput, OutputType};
use crate::password;
use rtoolbox::env::Env;
use rtoolbox::safe_string::SafeString;

use std::ffi::OsStr;
use std::io::Write;
use std::ops::Deref;
use std::process::{Command, Stdio};

#[cfg(all(unix, not(target_os = "macos")))]
use crate::quale::which;

fn copy_with_command(program: impl AsRef<OsStr>, args: &[&str], secret: &str) -> Result<(), ()> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| ())?;

    let write_result = child
        .stdin
        .take()
        .ok_or(())
        .and_then(|mut stdin| stdin.write_all(secret.as_bytes()).map_err(|_| ()));
    if write_result.is_err() {
        // Reap the child even when writing to its stdin fails.
        let _ = child.wait();
        return Err(());
    }

    if child.wait().map_err(|_| ())?.success() {
        Ok(())
    } else {
        Err(())
    }
}

#[cfg(target_os = "macos")]
pub fn copy_to_clipboard(s: &SafeString, _env: &dyn Env) -> Result<(), ()> {
    copy_with_command("pbcopy", &[], s.deref().as_str())
}

#[cfg(windows)]
pub fn copy_to_clipboard(s: &SafeString, _env: &dyn Env) -> Result<(), ()> {
    copy_with_command("clip.exe", &[], s.deref().as_str())
}

#[cfg(all(unix, not(target_os = "macos")))]
fn wayland_clipboards(secret: &str, env: &dyn Env) -> Result<(), ()> {
    match which("wl-copy", env) {
        Some(wl_copy) => copy_with_command(wl_copy, &[], secret),
        None => Err(()),
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn x11_clipboards(secret: &str, env: &dyn Env) -> Result<(), ()> {
    match which("xsel", env) {
        Some(xsel) => copy_with_command(xsel, &["-ib"], secret),
        None => match which("xclip", env) {
            Some(xclip) => copy_with_command(xclip, &["-selection", "clipboard"], secret),
            None => Err(()),
        },
    }
}

// On UNIX, the most stable way to copy to the clipboard is using one of the existing
// tools: wl-copy, xsel and xclip.
#[cfg(all(unix, not(target_os = "macos")))]
pub fn copy_to_clipboard(s: &SafeString, env: &dyn Env) -> Result<(), ()> {
    let secret = s.deref().as_str();
    match env.var_os("XDG_SESSION_TYPE") {
        Some(s) if s == "wayland" => {
            wayland_clipboards(secret, env).or_else(|_| x11_clipboards(secret, env))
        }
        _ => x11_clipboards(secret, env),
    }
}

#[cfg(target_os = "macos")]
pub fn paste_keys() -> &'static str {
    "Cmd+V"
}

#[cfg(not(target_os = "macos"))]
pub fn paste_keys() -> &'static str {
    "Ctrl+V"
}

pub fn confirm_password_retrieved(
    show: bool,
    password: &password::v2::Password,
    io: &mut impl CliInputOutput,
    env: &dyn Env,
) {
    if show {
        io.success(
            format!("Alright! Here is your password for {}:", password.name),
            OutputType::Standard,
        );
        io.success(
            format!("Username: {}", password.username),
            OutputType::Standard,
        );
        io.success(
            format!("Password: {}", password.password.deref()),
            OutputType::Standard,
        );
    } else {
        if copy_to_clipboard(&password.password, env).is_err() {
            io.success(
                format!(
                    "Hmm, I tried to copy your new password to your clipboard, but \
                     something went wrong. You can see it with `rooster get '{}' --show`",
                    password.name
                ),
                OutputType::Standard,
            );
        } else {
            io.success(
                format!("Alright! Here is your password for {}:", password.name),
                OutputType::Standard,
            );
            io.success(
                format!("Username: {}", password.username),
                OutputType::Standard,
            );
            io.success(
                format!(
                    "Password: ******** (copied to clipboard, paste with {})",
                    paste_keys()
                ),
                OutputType::Standard,
            );
        }
    }
}
