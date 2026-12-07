/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

//! The skin of an account, for the head next to it: asked of Mojang, which the launcher already talks to for the
//! game, so no other service learns which accounts are on this computer. The interface cuts the head out of the skin.

use std::collections::HashMap;
use std::sync::Mutex;

use anyhow::{Context, Result};
use base64::Engine;

/// The skins already looked up in this session (`None`: the account has none, or no account owns that name).
static CACHE: Mutex<Option<HashMap<String, Option<String>>>> = Mutex::new(None);

/// The skin texture's address for an account's uuid, or for a name (offline accounts show the skin of whoever owns
/// that nickname, if anyone does). `None` when there is none to show.
pub async fn skin_url(http: &reqwest::Client, who: &str) -> Option<String> {
    let key = who.to_ascii_lowercase();
    if let Some(hit) = CACHE.lock().unwrap().get_or_insert_with(HashMap::new).get(&key) {
        return hit.clone();
    }
    // A failure (no internet, Mojang busy) is not kept: the next look tries again.
    let found = lookup(http, who).await.ok()?;
    CACHE.lock().unwrap().get_or_insert_with(HashMap::new).insert(key, found.clone());
    found
}

async fn lookup(http: &reqwest::Client, who: &str) -> Result<Option<String>> {
    let uuid = if is_uuid(who) {
        who.replace('-', "")
    } else {
        if !is_name(who) {
            return Ok(None);
        }
        let resp = http.get(format!("https://api.mojang.com/users/profiles/minecraft/{who}")).send().await?;
        // No account owns that name.
        if resp.status() == reqwest::StatusCode::NOT_FOUND || resp.status() == reqwest::StatusCode::NO_CONTENT {
            return Ok(None);
        }
        let v: serde_json::Value = resp.error_for_status()?.json().await?;
        match v["id"].as_str() {
            Some(id) => id.to_string(),
            None => return Ok(None),
        }
    };
    let resp = http.get(format!("https://sessionserver.mojang.com/session/minecraft/profile/{uuid}")).send().await?;
    if resp.status() == reqwest::StatusCode::NOT_FOUND || resp.status() == reqwest::StatusCode::NO_CONTENT {
        return Ok(None);
    }
    let profile: serde_json::Value = resp.error_for_status()?.json().await?;
    Ok(skin_of_profile(&profile))
}

/// The skin address in a session server profile (its `textures` property, base64 JSON), always over https.
fn skin_of_profile(profile: &serde_json::Value) -> Option<String> {
    let props = profile["properties"].as_array()?;
    let value = props.iter().find(|p| p["name"] == "textures")?["value"].as_str()?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(value).ok()?;
    let textures: serde_json::Value = serde_json::from_slice(&bytes).context("textures").ok()?;
    let url = textures["textures"]["SKIN"]["url"].as_str()?;
    let url = url.strip_prefix("http://").map(|rest| format!("https://{rest}")).unwrap_or_else(|| url.to_string());
    // Only Mojang's own texture server.
    url.starts_with("https://textures.minecraft.net/").then_some(url)
}

fn is_uuid(s: &str) -> bool {
    let hex: String = s.chars().filter(|c| *c != '-').collect();
    hex.len() == 32 && hex.chars().all(|c| c.is_ascii_hexdigit())
}

/// A valid Minecraft name (3 to 16 letters, digits or underscores): anything else is not sent anywhere.
fn is_name(s: &str) -> bool {
    (3..=16).contains(&s.len()) && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_skin_from_a_profile() {
        let textures = r#"{"textures":{"SKIN":{"url":"http://textures.minecraft.net/texture/abc"}}}"#;
        let value = base64::engine::general_purpose::STANDARD.encode(textures);
        let profile = serde_json::json!({"id": "x", "properties": [{"name": "textures", "value": value}]});
        assert_eq!(skin_of_profile(&profile).as_deref(), Some("https://textures.minecraft.net/texture/abc"));
    }

    #[test]
    fn refuses_other_hosts_and_bad_input() {
        let textures = r#"{"textures":{"SKIN":{"url":"https://example.com/skin.png"}}}"#;
        let value = base64::engine::general_purpose::STANDARD.encode(textures);
        let profile = serde_json::json!({"properties": [{"name": "textures", "value": value}]});
        assert_eq!(skin_of_profile(&profile), None);
        assert_eq!(skin_of_profile(&serde_json::json!({})), None);
        assert!(is_uuid("069a79f4-44e9-4726-a5be-fca90e38aaf5") && is_uuid("069a79f444e94726a5befca90e38aaf5"));
        assert!(is_name("Notch") && !is_name("a b") && !is_name("x") && !is_name("../etc"));
    }
}
