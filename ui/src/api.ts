/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

import { invoke as tauriInvoke } from '@tauri-apps/api/core'
import { listen as tauriListen, UnlistenFn } from '@tauri-apps/api/event'

import type { LangChoice } from './i18n'
import { inTauri, mockInvoke } from './preview'

const invoke = <T,>(cmd: string, args?: Record<string, unknown>): Promise<T> =>
    (inTauri ? tauriInvoke<T>(cmd, args) : (mockInvoke(cmd, args) as Promise<T>))
const listen = <T,>(event: string, f: (e: { payload: T }) => void): Promise<UnlistenFn> =>
    inTauri ? tauriListen<T>(event, f) : Promise.resolve(() => {})

/** Progress of a long-running step (mirrors stein-core's Progress). */
export type Progress = { step: string; done: number; total: number; detail: string }

export type Account = { uuid: string; name: string; offline: boolean; verified: number }
export type ModView = {
    id: string
    name: string
    version: string
    description: string
    enabled: boolean
    /** The version in the mods folder (null: not installed yet). */
    installedVersion: string | null
    /** Third-party mod (from a source the player added), and that source. */
    thirdParty: boolean
    sourceName: string
    source: string
    /** The version the next Play installs is a test one. */
    test: boolean
    /** The next Play installs an older version than the one in the folder (test versions turned off). */
    older: boolean
    /** No version works with the chosen Stein Loader: the Loader it asks for (the file stays as it is). */
    needsLoader: string | null
}
/** One release in the "Novidades" page: a version of the pack (`id` "pack") or of a mod. */
export type ChangeView = {
    id: string
    name: string
    version: string
    /** YYYY-MM-DD, or empty. */
    date: string
    /** The version the next Play installs (or keeps). */
    inUse: boolean
    /** A mod the player added (an extra or another author's): shown in its own tab. */
    thirdParty: boolean
    /** Markdown. */
    notes: string
}
/** A mod the installed Stein Loader may not run (the check before the game opens); it never blocks. */
export type ModWarning = {
    modId: string
    name: string
    version: string
    /** What the mod uses that the Loader does not have ("Render.text(String, int, int)"). */
    missing: string[]
    /** A known break written down in the registry, in the player's language. */
    reason: string | null
    /** What its mixins aim at that may not work, and its conflicts with other mods. */
    mixins: MixinIssue[]
}
/**
 * One finding of the mixin check: a mixin aiming at something the Stein Bridge rewrote, at the game's OpenGL or at
 * Stein's own classes, or clashing with another mod. The texts are in `mixinText.ts`.
 */
export type MixinIssue = {
    code: MixinIssueCode
    /** It most likely does not work (otherwise it may only behave differently). */
    error: boolean
    /** The mixin class ("FovMixin"). */
    mixin: string
    /** What it aims at ("EntityRenderer.getFOVModifier"). */
    target: string
    /** The other mod, in a conflict. */
    other: string | null
    /** What to use instead, from the Bridge's table (English); empty when there is none. */
    hint: string
}
export type MixinIssueCode =
    | 'gfx'
    | 'body'
    | 'redirect'
    | 'redirectCall'
    | 'lwjgl'
    | 'steinClass'
    | 'bothOverwrite'
    | 'bothRedirect'
    | 'overwriteInjected'
    | 'injectOverwritten'
/** Something the next Play installs (from is null), updates, or removes (to is null). */
export type Change = { id: string; name: string; from: string | null; to: string | null; thirdParty: boolean }
/** A third-party mod source the player added. */
export type Source = { url: string; name: string; author: string }
/** A source that has been read, shown for review before it is added. */
export type SourcePreview = { url: string; host: string; name: string; author: string; homepage: string; mods: ModView[] }
export type News = { title: string; text: string; url: string }

export type AppState = {
    version: string
    /** A genuine account exists; without one only the sign-in screen is shown (and offline accounts are locked). */
    hasOwner: boolean
    loader: string | null
    bridgeVersion: string | null
    loaderLibrary: string | null
    updates: Change[]
    ready: boolean
    portable: boolean
    dir: string
    accounts: Account[]
    current: string | null
    mods: ModView[]
    closeOnPlay: boolean
    news: News | null
    running: boolean
    /** The graphics API Stein GFX draws with (Vulkan is the default). */
    gfxApi: GfxApi
    /** Third-party mod sources. */
    sources: Source[]
    /** A one-time notice (e.g. a mod that moved to a third-party source). */
    notice: string | null
    /** Developer options: the Stein log topics (shared with the game's Log tab) and the extra Java arguments. */
    logTopics: LogTopic[]
    jvmArgs: string
    /** The project's addresses from the Stein registry; empty strings before the first index. */
    links: Links
    /** The Stein version the next Play installs when it is a test one; null otherwise. */
    testPack: string | null
    /** "Versões de teste": the newest test versions of the Stein and of the mods. */
    testVersions: boolean
    /** What the next Play runs. */
    run: RunView
    /** The interface language chosen: "auto" (the system's) or a language. */
    language: LangChoice
    /** Diagnostic mode: the game records with Java Flight Recorder from boot. */
    diagnostic: boolean
}

/** New lines of the game's session log (`logs/stein/latest.log`). */
export type ConsoleChunk = {
    /** The session's identity; pass it back with the offset. */
    id: string
    offset: number
    lines: string[]
    /** A new session started: the lines replace what is shown. */
    reset: boolean
    /** There is a session log at all. */
    exists: boolean
}

/** An archived game session (`logs/stein/<date>-<n>.zip`). */
export type ConsoleSession = { name: string; size: number; modified: number }

/** One graphics mode measured by the benchmark. */
export type BenchResult = { mode: string; fps: number; low1: number }

/** The game's `logs/stein/bench-status.json`. */
export type BenchStatus = {
    session: string
    state: 'opening' | 'running' | 'reopening' | 'done' | 'failed' | string
    mode: string
    modesLeft: string[]
    part: string
    partIndex: number
    parts: number
    event: string
    report: string | null
    results: BenchResult[]
    pid: number | null
    time: number
}

/** The benchmark's status; `stale` when it is not finished and the game has not written for a minute. */
export type BenchView = { status: BenchStatus | null; stale: boolean }

/** What the next Play runs, for the summary under the button. */
export type RunView = {
    /** The Stein version; null before the registry was read. */
    stein: string | null
    test: boolean
    /** The game's Java ("25.0.4.1"); null before it is installed. */
    java: string | null
    /** The graphics API the game starts with. */
    api: GfxApi
    memoryGb: number
}

/** The Discord invite and the player-head image service (`{uuid}` and `{size}` are filled in). */
export type Links = { discord: string; heads: string }

/** A Stein log topic, by the key the game stores it under. */
export type LogTopic = { key: string; on: boolean }

export type GfxApi = 'opengl' | 'vulkan'

export type DeviceCode = { userCode: string; verificationUri: string; expiresIn: number }

export const api = {
    state: () => invoke<AppState>('app_state'),
    loadIndex: () => invoke<void>('load_index'),
    loginBegin: () => invoke<DeviceCode>('login_begin'),
    loginFinish: () => invoke<Account>('login_finish'),
    loginCancel: () => invoke<void>('login_cancel'),
    selectAccount: (uuid: string) => invoke<void>('select_account', { uuid }),
    addOfflineAccount: (name: string) => invoke<Account>('add_offline_account', { name }),
    removeAccount: (uuid: string) => invoke<void>('remove_account', { uuid }),
    setMod: (id: string, enabled: boolean) => invoke<void>('set_mod', { id, enabled }),
    inspectSource: (text: string) => invoke<SourcePreview>('inspect_source', { text }),
    addSource: (url: string) => invoke<void>('add_source', { url }),
    removeSource: (url: string) => invoke<void>('remove_source', { url }),
    dismissNotice: () => invoke<void>('dismiss_notice'),
    setTestVersions: (value: boolean) => invoke<void>('set_test_versions', { value }),
    /** Every release with notes, newest first (the "Novidades" page). */
    changelog: () => invoke<ChangeView[]>('changelog'),
    setCloseOnPlay: (value: boolean) => invoke<void>('set_close_on_play', { value }),
    setGfxApi: (value: GfxApi) => invoke<void>('set_gfx_api', { value }),
    setLogTopic: (key: string, value: boolean) => invoke<void>('set_log_topic', { key, value }),
    setJvmArgs: (value: string) => invoke<void>('set_jvm_args', { value }),
    /**
     * Prepares and opens the game. Mods the installed Stein Loader may not run come back instead, with the game closed;
     * `anyway` opens it with them (and the same warnings do not ask again).
     */
    play: (debug = false, anyway = false) => invoke<ModWarning[]>('play', { debug, anyway }),
    openCrashLog: () => invoke<void>('open_crash_log'),
    openPath: (kind: 'game' | 'mods' | 'logs' | 'steinlogs' | 'screenshots' | 'reports' | 'launcherlogs') =>
        invoke<void>('open_path', { kind }),
    /** Saves the language choice. */
    setLanguage: (value: LangChoice) => invoke<void>('set_language', { value }),
    /** Tells the launcher the language in effect (for its own texts and the installer's). */
    useLanguage: (lang: string) => invoke<void>('use_language', { lang }),
    setDiagnostic: (value: boolean) => invoke<void>('set_diagnostic', { value }),
    /** The game's session log after `offset` (pass back the `id` and `offset` of the last chunk). */
    consoleRead: (id: string, offset: number) => invoke<ConsoleChunk>('console_read', { id, offset }),
    consoleSessions: () => invoke<ConsoleSession[]>('console_sessions'),
    consoleSession: (name: string) => invoke<string[]>('console_session', { name }),
    /** Prepares and opens the game in benchmark mode; the launcher stays open. */
    benchStart: () => invoke<void>('bench_start'),
    benchStatus: () => invoke<BenchView>('bench_status'),
    benchCancel: () => invoke<void>('bench_cancel'),
    benchOpenReport: () => invoke<void>('bench_open_report'),
    /** Builds the report zip, shows it in the file manager and returns its path. */
    makeReport: () => invoke<string>('make_report'),
    openUrl: (url: string) => invoke<void>('open_url', { url }),
}

export const onProgress = (f: (p: Progress) => void): Promise<UnlistenFn> =>
    listen<Progress>('progress', (e) => f(e.payload))

/** Payload is "running", "closed" or "crashed:<exit code>". */
export const onGame = (f: (s: string) => void): Promise<UnlistenFn> => listen<string>('game', (e) => f(e.payload))

/**
 * The skin texture of an account (its uuid, or the name of an offline one), asked of Mojang by the launcher: no other
 * service learns which accounts are here. Null when there is none; the head then shows the name's initial.
 */
export const accountSkin = (who: string) => invoke<string | null>('account_skin', { who })

/**
 * The launcher is about to update itself to the given version: it swaps its own executable and relaunches it. An
 * empty version means the update failed and the launcher carries on.
 */
export const onSelfUpdate = (f: (version: string) => void): Promise<UnlistenFn> =>
    listen<string>('self-update', (e) => f(e.payload))
