/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

/**
 * The interface's translations: every text the player reads goes through `t(key)`. The texts live in one file per area
 * (`common.ts`, `settings.ts`, ...), each with the three languages; Portuguese is the source and the other two must have
 * the same keys (the type checker enforces it).
 *
 * The language is the player's choice in Settings, or the system's ("auto", the default). It is held in a React
 * context, so a new choice applies at once without restarting the launcher.
 */
import { createContext, useContext } from 'react'

import { accounts } from './accounts'
import { app } from './app'
import { bench } from './bench'
import { changelog } from './changelog'
import { common } from './common'
import { consoleTexts } from './console'
import { login } from './login'
import { mods } from './mods'
import { play } from './play'
import { settings } from './settings'

/** The languages of the interface (the same codes as the game's `.lang` files). */
export type Lang = 'pt_BR' | 'en_US' | 'es_ES'
/** What the player chose: a language, or the system's. */
export type LangChoice = 'auto' | Lang

export const LANGS: Lang[] = ['pt_BR', 'en_US', 'es_ES']

const pt_BR = {
    ...common.pt_BR,
    ...app.pt_BR,
    ...login.pt_BR,
    ...play.pt_BR,
    ...mods.pt_BR,
    ...changelog.pt_BR,
    ...accounts.pt_BR,
    ...settings.pt_BR,
    ...consoleTexts.pt_BR,
    ...bench.pt_BR,
}
export type TextKey = keyof typeof pt_BR

const TEXTS: Record<Lang, Record<TextKey, string>> = {
    pt_BR,
    en_US: {
        ...common.en_US,
        ...app.en_US,
        ...login.en_US,
        ...play.en_US,
        ...mods.en_US,
        ...changelog.en_US,
        ...accounts.en_US,
        ...settings.en_US,
        ...consoleTexts.en_US,
        ...bench.en_US,
    },
    es_ES: {
        ...common.es_ES,
        ...app.es_ES,
        ...login.es_ES,
        ...play.es_ES,
        ...mods.es_ES,
        ...changelog.es_ES,
        ...accounts.es_ES,
        ...settings.es_ES,
        ...consoleTexts.es_ES,
        ...bench.es_ES,
    },
}

/** Values for the `{name}` placeholders of a text. */
export type Vars = Record<string, string | number>

/** The text of `key` in `lang`, with its `{name}` placeholders filled in. */
export function translate(lang: Lang, key: TextKey, vars?: Vars): string {
    const text = TEXTS[lang][key] ?? TEXTS.en_US[key] ?? key
    if (!vars) return text
    return text.replace(/\{(\w+)\}/g, (all, name: string) => (name in vars ? String(vars[name]) : all))
}

/**
 * The system's language, from the web view (which follows the operating system): Portuguese and Spanish by their
 * prefix, English for everything else, since it is the language most players without one of the three read.
 */
export function systemLang(): Lang {
    const tags = typeof navigator === 'undefined' ? [] : [...(navigator.languages ?? []), navigator.language]
    for (const tag of tags) {
        const t = (tag ?? '').toLowerCase()
        if (t.startsWith('pt')) return 'pt_BR'
        if (t.startsWith('es')) return 'es_ES'
        if (t.startsWith('en')) return 'en_US'
    }
    return 'en_US'
}

/** The language in effect for a choice. */
export function resolveLang(choice: string | null | undefined): Lang {
    return LANGS.includes(choice as Lang) ? (choice as Lang) : systemLang()
}

/** The translation function bound to a language. */
export type T = (key: TextKey, vars?: Vars) => string

export const LangContext = createContext<{ lang: Lang; t: T }>({
    lang: 'en_US',
    t: (key, vars) => translate('en_US', key, vars),
})

/** The translation function for the language in effect. */
export function useT(): T {
    return useContext(LangContext).t
}

/** The language in effect. */
export function useLang(): Lang {
    return useContext(LangContext).lang
}
