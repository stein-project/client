/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

/**
 * The game's session log as it grows: polls the launcher a few times a second while mounted (less often with the
 * window in the background) and keeps the newest {@link MAX_LINES} lines.
 */
import { useEffect, useState } from 'react'

import { api } from './api'

/** The most lines kept: a long session must not take the launcher's memory. */
export const MAX_LINES = 20_000

const POLL_MS = 250
const HIDDEN_POLL_MS = 1500

export type GameLog = {
    lines: string[]
    /** There is a session log at all. */
    exists: boolean
    /** Older lines dropped to stay under {@link MAX_LINES}. */
    dropped: number
    /** The first read has come back. */
    loaded: boolean
}

export function useGameLog(): GameLog {
    const [log, setLog] = useState<GameLog>({ lines: [], exists: false, dropped: 0, loaded: false })
    useEffect(() => {
        let id = ''
        let offset = 0
        let stopped = false
        let timer: ReturnType<typeof setTimeout> | undefined
        const tick = async () => {
            try {
                const c = await api.consoleRead(id, offset)
                id = c.id
                offset = c.offset
                setLog((prev) => {
                    if (!c.reset && c.lines.length === 0) {
                        return prev.loaded && prev.exists === c.exists ? prev : { ...prev, exists: c.exists, loaded: true }
                    }
                    let lines = c.reset ? c.lines : prev.lines.concat(c.lines)
                    let dropped = c.reset ? 0 : prev.dropped
                    if (lines.length > MAX_LINES) {
                        dropped += lines.length - MAX_LINES
                        lines = lines.slice(lines.length - MAX_LINES)
                    }
                    return { lines, exists: c.exists, dropped, loaded: true }
                })
            } catch {
                // The next poll tries again.
            }
            if (!stopped) timer = setTimeout(tick, document.hidden ? HIDDEN_POLL_MS : POLL_MS)
        }
        tick()
        return () => {
            stopped = true
            clearTimeout(timer)
        }
    }, [])
    return log
}
