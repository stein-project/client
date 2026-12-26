/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

/**
 * Reading the game's log lines for the console: each line's level (for the colour and the level filter) and its tag
 * (the Stein Bridge's `[tag] message` prefix, for the tag filter).
 *
 * A stack trace's lines (`\tat ...`, `... 12 more`) carry no level or tag of their own: they take the exception's, so
 * filtering by errors or by a tag keeps the whole trace together.
 */

export type Level = 'error' | 'warn' | 'watchdog' | 'info'

export type LineInfo = { level: Level; tag: string | null }

/** `[gfx]`, `[watchdog]`: a lowercase word, so `[10:00:12]` and `[Client thread/WARN]` are not tags. */
const TAG = /^\[([a-z][a-z0-9_.-]{0,23})\]/
const STACK = /^\s+(at |\.\.\. \d+ more)/
const ERROR = /ERROR\]|\bERROR\b|Exception\b|^Caused by|\b\w+Error\b(?=:|$|\s)|\bSEVERE\b|\bFATAL\b/
const WARN = /WARN\]|\bWARN\b|\bwarning\b/i

export function classify(lines: string[]): LineInfo[] {
    const out: LineInfo[] = new Array(lines.length)
    let prev: LineInfo = { level: 'info', tag: null }
    for (let i = 0; i < lines.length; i++) {
        const line = lines[i]
        let info: LineInfo
        if (STACK.test(line) && prev.level === 'error') {
            info = prev
        } else {
            const tag = TAG.exec(line)?.[1] ?? null
            info = { level: levelOf(line, tag), tag }
            // An exception's first line rarely has a tag: it follows the tagged line that reported it.
            if (!tag && info.level === 'error' && prev.level === 'error') info = { level: 'error', tag: prev.tag }
        }
        out[i] = info
        prev = info
    }
    return out
}

function levelOf(line: string, tag: string | null): Level {
    if (tag === 'watchdog') return 'watchdog'
    if (ERROR.test(line)) return 'error'
    if (WARN.test(line)) return 'warn'
    return 'info'
}

/** The level filter: everything, warnings (watchdog hitches included) and errors, or errors only. */
export type LevelFilter = 'all' | 'warn' | 'error'

export function passesLevel(level: Level, filter: LevelFilter): boolean {
    if (filter === 'all') return true
    if (filter === 'error') return level === 'error'
    return level !== 'info'
}

/** The tags present, sorted, for the tag filter. */
export function tagsOf(infos: LineInfo[]): string[] {
    const set = new Set<string>()
    for (const i of infos) if (i.tag) set.add(i.tag)
    return [...set].sort()
}
