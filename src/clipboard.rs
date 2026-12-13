//! Put text on the system clipboard with the tool that fits the session
//! (TUI-CLIP-001).

use std::io::Write;
use std::process::{Command, Stdio};

type Tool = (&'static str, &'static [&'static str]);

const PBCOPY: Tool = ("pbcopy", &[]);
const WL_COPY: Tool = ("wl-copy", &[]);
const XCLIP: Tool = ("xclip", &["-selection", "clipboard"]);
const XSEL: Tool = ("xsel", &["--clipboard", "--input"]);

/// The tools worth trying, best first, for a session with these displays.
fn tools(mac: bool, wayland: bool, x11: bool) -> Vec<Tool> {
    let mut v = Vec::new();
    if mac {
        v.push(PBCOPY);
    }
    if wayland {
        v.push(WL_COPY);
    }
    if x11 {
        v.extend([XCLIP, XSEL]);
    }
    v
}

/// Feed `text` to each tool until one exits successfully; name it.
fn first_success(tools: &[Tool], text: &str) -> Option<&'static str> {
    tools.iter().find_map(|&(cmd, args)| {
        let mut child = Command::new(cmd)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        // Dropping stdin closes it, which the tool needs before it can exit.
        let written = child.stdin.take()?.write_all(text.as_bytes()).is_ok();
        let ok = child.wait().is_ok_and(|s| s.success());
        (written && ok).then_some(cmd)
    })
}

/// What to tell the user when `copy` returns `None`.
pub fn hint() -> &'static str {
    let set = |name| std::env::var_os(name).is_some_and(|v| !v.is_empty());
    if set("SSH_CONNECTION") {
        "your terminal may not support copy over SSH"
    } else if cfg!(target_os = "macos") {
        "pbcopy failed"
    } else if set("WAYLAND_DISPLAY") {
        "install wl-clipboard"
    } else {
        "install xclip"
    }
}

/// Copy `text` to the local clipboard; `None` when no tool could.
pub fn copy(text: &str) -> Option<&'static str> {
    // Tests drive the copy buttons; they must not replace the user's clipboard.
    if cfg!(test) {
        return None;
    }
    let set = |name| std::env::var_os(name).is_some_and(|v| !v.is_empty());
    // Over SSH, pbcopy would fill the remote Mac's clipboard, not the user's.
    let mac = cfg!(target_os = "macos") && !set("SSH_CONNECTION");
    first_success(&tools(mac, set("WAYLAND_DISPLAY"), set("DISPLAY")), text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(mac: bool, wayland: bool, x11: bool) -> Vec<&'static str> {
        tools(mac, wayland, x11).iter().map(|t| t.0).collect()
    }

    #[test]
    fn tools_follow_the_session() {
        assert_eq!(names(false, false, true), ["xclip", "xsel"]);
        assert_eq!(names(false, true, false), ["wl-copy"]);
        assert_eq!(names(false, true, true), ["wl-copy", "xclip", "xsel"]);
        assert_eq!(names(true, false, false), ["pbcopy"]);
        assert!(names(false, false, false).is_empty());
    }

    #[test]
    fn a_failing_or_missing_tool_falls_through() {
        let t: [Tool; 3] = [("false", &[]), ("tetron-no-such-tool", &[]), ("cat", &[])];
        assert_eq!(first_success(&t, "x"), Some("cat"));
        assert_eq!(first_success(&t[..2], "x"), None);
    }
}
