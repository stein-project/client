/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

//! Removing what must never leave the player's computer from text the launcher writes or packs: session tokens,
//! e-mails and the Windows (or home folder) user name in paths. Used by the launcher's log and by the report.
//!
//! Patterns rather than a list of known secrets: a log line or a game file may carry a token the launcher never saw
//! (another launcher's, a mod's). The secrets the launcher does know (the session's token) are also replaced literally,
//! in case one ever has a shape the patterns miss.

use std::sync::OnceLock;

use regex::Regex;

struct Patterns {
    jwt: Regex,
    access_token_arg: Regex,
    token_value: Regex,
    email: Regex,
    windows_user: Regex,
    unix_home: Regex,
}

fn patterns() -> &'static Patterns {
    static P: OnceLock<Patterns> = OnceLock::new();
    P.get_or_init(|| Patterns {
        // A JWT: three base64url parts, the first one a JSON header ("eyJ" is `{"`).
        jwt: Regex::new(r"eyJ[A-Za-z0-9_-]{4,}\.[A-Za-z0-9_-]{4,}\.[A-Za-z0-9_-]*").unwrap(),
        // The game's command line: `--accessToken <value>`.
        access_token_arg: Regex::new(r"(?i)(--accessToken[ =])\S+").unwrap(),
        // `token: x`, `"accessToken": "x"`, `refresh_token=x`, `session=x`...
        token_value: Regex::new(
            r#"(?i)((?:access|refresh|id|session|auth|bearer|client)?[_-]?(?:token|secret|password|session)"?\s*[:=]\s*"?)[^\s",}&]+"#,
        )
        .unwrap(),
        email: Regex::new(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}").unwrap(),
        // `C:\Users\<name>\`, with one or two backslashes (escaped in JSON) or forward slashes.
        windows_user: Regex::new(r"(?i)([A-Z]:(?:\\\\|\\|/)Users(?:\\\\|\\|/))([^\\/:*?<>|\r\n]+?)((?:\\\\|\\|/)|$)")
            .unwrap(),
        unix_home: Regex::new(r"(/(?:home|Users)/)([^/\s]+)(/|$)").unwrap(),
    })
}

/// The text with tokens, e-mails and user names replaced. `secrets` are extra values replaced as they are (empty or
/// very short ones are ignored: replacing "0" would wreck the text).
pub fn text(input: &str, secrets: &[&str]) -> String {
    let p = patterns();
    let mut out = input.to_string();
    for s in secrets.iter().filter(|s| s.len() >= 8) {
        out = out.replace(s, "<token>");
    }
    out = p.jwt.replace_all(&out, "<token>").into_owned();
    out = p.access_token_arg.replace_all(&out, "${1}<token>").into_owned();
    out = p.token_value.replace_all(&out, "${1}<redacted>").into_owned();
    out = p.email.replace_all(&out, "<email>").into_owned();
    out = p.windows_user.replace_all(&out, "${1}<user>${3}").into_owned();
    out = p.unix_home.replace_all(&out, "${1}<user>${3}").into_owned();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_go() {
        let jwt = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U";
        assert_eq!(text(&format!("token {jwt} end"), &[]), "token <token> end");
        assert_eq!(text("--accessToken abc.def.ghi --version 1.8.9", &[]), "--accessToken <token> --version 1.8.9");
        assert_eq!(
            text(r#"{"accessToken": "xyz123", "name": "Steve"}"#, &[]),
            r#"{"accessToken": "<redacted>", "name": "Steve"}"#
        );
        assert_eq!(text("token: abcdef", &[]), "token: <redacted>");
        assert_eq!(text("refresh_token=abc&x=1", &[]), "refresh_token=<redacted>&x=1");
        assert_eq!(text("secret value MyVerySecret1 here", &["MyVerySecret1"]), "secret value <token> here");
        assert_eq!(text("access 0", &["0"]), "access 0");
    }

    #[test]
    fn emails_and_users_go() {
        assert_eq!(text("mail me at some.one+x@mail.example.com now", &[]), "mail me at <email> now");
        assert_eq!(
            text(r"C:\Users\Jo Silva\AppData\Roaming\.steinclient", &[]),
            r"C:\Users\<user>\AppData\Roaming\.steinclient"
        );
        assert_eq!(text(r#""c:\\Users\\jo\\x""#, &[]), r#""c:\\Users\\<user>\\x""#);
        assert_eq!(
            text("C:/Users/jo/x and /home/jo/.steinclient", &[]),
            "C:/Users/<user>/x and /home/<user>/.steinclient"
        );
        assert_eq!(text("/Users/jo", &[]), "/Users/<user>");
    }

    #[test]
    fn ordinary_lines_stay() {
        for line in [
            "[gfx] Vulkan 1.3 on NVIDIA GeForce RTX 4060, driver 617.42",
            "[watchdog] hitch 420 ms in render",
            "java.lang.IllegalStateException: x",
            "-Xmx3G -XX:+UseZGC -Dstein.client=0.3.16",
        ] {
            assert_eq!(text(line, &[]), line);
        }
    }
}
