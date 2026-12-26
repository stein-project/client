/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

import { useEffect, useState } from 'react'

import { api, ConsoleSession } from '../api'
import { LogView } from '../components/LogView'
import { ReportButton } from '../components/ReportButton'
import { Icon } from '../ds/Icon'
import { useLang, useT } from '../i18n'
import { useGameLog } from '../useGameLog'

/** The Console: the game's session log live, or an archived session, with the report at hand. */
export function ConsolePage() {
    const t = useT()
    const [sessions, setSessions] = useState<ConsoleSession[]>([])
    const [picked, setPicked] = useState('')
    useEffect(() => {
        api.consoleSessions().then(setSessions).catch(() => setSessions([]))
    }, [])
    return (
        <div className="page page--wide">
            <div className="page__head">
                <div className="eyebrow">V · {t('console.title')}</div>
                <h1 className="page__title">{t('console.title')}</h1>
                <p className="page__lead">{t('console.lead')}</p>
            </div>
            <div className="logv__sessions">
                <SessionPicker sessions={sessions} picked={picked} onPick={setPicked} />
            </div>
            {picked ? <ArchivedLog name={picked} /> : <LiveLog />}
            <div className="actions">
                <button className="btn btn-ghost" onClick={() => api.openPath('steinlogs')}>
                    <Icon name="folder" size={14} stroke={1.4} />
                    {t('console.openFolder')}
                </button>
                <ReportButton />
            </div>
        </div>
    )
}

function SessionPicker({
    sessions,
    picked,
    onPick,
}: {
    sessions: ConsoleSession[]
    picked: string
    onPick: (name: string) => void
}) {
    const t = useT()
    const lang = useLang()
    const when = (ms: number) => new Date(ms).toLocaleString(lang.replace('_', '-'))
    return (
        <select
            className="input vpick__select vpick__select--wide"
            value={picked}
            onChange={(e) => onPick(e.target.value)}
            aria-label={t('console.session')}
        >
            <option value="">{t('console.current')}</option>
            {sessions.map((s) => (
                <option key={s.name} value={s.name}>
                    {s.name.replace(/\.zip$/, '')} · {when(s.modified)}
                </option>
            ))}
        </select>
    )
}

/** The current session, growing as the game writes. */
export function LiveLog({ height }: { height?: number }) {
    const t = useT()
    const log = useGameLog()
    return (
        <LogView
            lines={log.lines}
            dropped={log.dropped}
            empty={log.loaded ? t('console.empty') : t('console.loading')}
            height={height}
        />
    )
}

function ArchivedLog({ name }: { name: string }) {
    const t = useT()
    const [lines, setLines] = useState<string[] | null>(null)
    const [error, setError] = useState('')
    useEffect(() => {
        setLines(null)
        setError('')
        api.consoleSession(name)
            .then(setLines)
            .catch((e) => setError(String(e)))
    }, [name])
    return <LogView lines={lines ?? []} empty={error || t('console.loading')} follow={false} />
}
