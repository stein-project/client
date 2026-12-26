/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

//! The language of the texts the core hands to the player (progress steps, error headlines, news and release notes).
//!
//! The interface resolves the player's choice (a language, or the system's) and tells the core which one is in effect;
//! until it does, the saved choice, or English when there is none. A process-wide value rather than an argument because the
//! texts come from deep inside preparation (downloads, the installer), far from any call the UI makes.

use std::sync::atomic::{AtomicU8, Ordering};

/// A language of the launcher, by the game's `.lang` code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    PtBr,
    EnUs,
    EsEs,
}

impl Lang {
    /// From a `.lang` code ("pt_BR", "en_US", "es_ES"); anything else is none.
    pub fn parse(code: &str) -> Option<Lang> {
        match code {
            "pt_BR" => Some(Lang::PtBr),
            "en_US" => Some(Lang::EnUs),
            "es_ES" => Some(Lang::EsEs),
            _ => None,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::PtBr => "pt_BR",
            Lang::EnUs => "en_US",
            Lang::EsEs => "es_ES",
        }
    }

    /// The code the Stein Loader installer takes in `--lang`.
    pub fn installer_code(self) -> &'static str {
        match self {
            Lang::PtBr => "pt",
            Lang::EnUs => "en",
            Lang::EsEs => "es",
        }
    }
}

/// The values a settings choice may hold: the system's ("auto") or one of the languages.
pub const CHOICES: &[&str] = &["auto", "pt_BR", "en_US", "es_ES"];

static CURRENT: AtomicU8 = AtomicU8::new(0);

/// The language in effect.
pub fn current() -> Lang {
    match CURRENT.load(Ordering::Relaxed) {
        1 => Lang::PtBr,
        2 => Lang::EsEs,
        _ => Lang::EnUs,
    }
}

/// Sets the language in effect (the interface calls it on start and whenever the player changes it).
pub fn set(lang: Lang) {
    CURRENT.store(
        match lang {
            Lang::EnUs => 0,
            Lang::PtBr => 1,
            Lang::EsEs => 2,
        },
        Ordering::Relaxed,
    );
}

/// The text for the language in effect.
pub fn pick(pt: &'static str, en: &'static str, es: &'static str) -> &'static str {
    match current() {
        Lang::PtBr => pt,
        Lang::EnUs => en,
        Lang::EsEs => es,
    }
}

/// A text of a per-language map (release notes, news) in the language in effect, else English, else Portuguese,
/// else any.
pub fn from_map<'a>(get: impl Fn(&str) -> Option<&'a str>, any: Option<&'a str>) -> Option<&'a str> {
    get(current().code()).or_else(|| get("en_US")).or_else(|| get("pt_BR")).or(any)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip() {
        for code in ["pt_BR", "en_US", "es_ES"] {
            assert_eq!(Lang::parse(code).unwrap().code(), code);
        }
        assert!(Lang::parse("auto").is_none());
        assert_eq!(Lang::EsEs.installer_code(), "es");
    }
}
