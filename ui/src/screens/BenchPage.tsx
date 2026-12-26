/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

import { useEffect, useState } from 'react'

import { api, AppState, BenchStatus, BenchView, onProgress } from '../api'
import { ErrorText } from '../components/ErrorText'
import { SectionHead } from '../components/SectionHead'
import { Icon } from '../ds/Icon'
import { TextKey, useT } from '../i18n'
import { LiveLog } from './ConsolePage'

const POLL_MS = 1000

/**
 * The benchmark: a warning before it starts, then the game's progress (from the status file it rewrites; the game
 * reopens itself for each graphics mode, so the launcher cannot follow its process) and the result at the end.
 * `active`: a run was started from this launcher and has not ended yet (kept by the App so it survives leaving the
 * page).
 */
export function BenchPage({
    state,
    active,
    setActive,
}: {
    state: AppState
    active: boolean
    setActive: (active: boolean) => void
}) {
    const t = useT()
    const [view, setView] = useState<BenchView>({ status: null, stale: false })
    const [starting, setStarting] = useState(false)
    const [step, setStep] = useState('')
    const [error, setError] = useState('')
    const [cancelled, setCancelled] = useState(false)
    const [intro, setIntro] = useState(false)
    const [showLog, setShowLog] = useState(true)
    useEffect(() => {
        let timer: ReturnType<typeof setTimeout> | undefined
        let stopped = false
        const poll = () =>
            api
                .benchStatus()
                .then(setView)
                .catch(() => {})
                .finally(() => {
                    if (!stopped) timer = setTimeout(poll, POLL_MS)
                })
        poll()
        return () => {
            stopped = true
            clearTimeout(timer)
        }
    }, [])
    useEffect(() => {
        const un = onProgress((p) => setStep(p.step))
        return () => {
            un.then((f) => f())
        }
    }, [])
    const status = view.status
    const finished = !!status && (status.state === 'done' || status.state === 'failed')
    useEffect(() => {
        if (finished && active) setActive(false)
    }, [finished, active])

    const start = async () => {
        setError('')
        setCancelled(false)
        setStarting(true)
        setView({ status: null, stale: false })
        try {
            await api.benchStart()
            setActive(true)
            setIntro(false)
        } catch (e) {
            setError(String(e))
        }
        setStarting(false)
    }
    const cancel = async () => {
        setError('')
        try {
            await api.benchCancel()
            setCancelled(true)
            setActive(false)
        } catch (e) {
            setError(String(e))
        }
    }
    const showIntro = intro || (!active && !starting && !status)
    return (
        <div className="page page--wide">
            <div className="page__head">
                <div className="eyebrow">IV · {t('bench.title')}</div>
                <h1 className="page__title">{t('bench.title')}</h1>
                <p className="page__lead">{t('bench.lead')}</p>
            </div>
            {showIntro ? (
                <BenchIntro starting={starting} step={step} onStart={start} />
            ) : (
                <div className="section">
                    <SectionHead n="I" label={stateLabel(t, status, active || starting, cancelled)} />
                    {starting && <p className="status">{step || t('bench.starting')}</p>}
                    {status && <BenchProgress status={status} />}
                    {view.stale && !cancelled && <p className="status status--err">{t('bench.stale')}</p>}
                    {status && status.results.length > 0 && <BenchResults state={state} status={status} />}
                    <div className="actions">
                        {active && !finished && !cancelled && (
                            <button className="btn btn-danger" onClick={cancel}>
                                <Icon name="x" size={14} stroke={1.4} />
                                {t('bench.cancel')}
                            </button>
                        )}
                        {finished && (
                            <button className="btn btn-ghost" onClick={() => api.benchOpenReport()}>
                                <Icon name="folder" size={14} stroke={1.4} />
                                {t('bench.openReport')}
                            </button>
                        )}
                        {(finished || cancelled || (!active && !starting)) && (
                            <button className="btn btn-ghost" onClick={() => setIntro(true)}>
                                <Icon name="restart" size={14} stroke={1.4} />
                                {t('bench.again')}
                            </button>
                        )}
                        <button className="btn btn-ghost" onClick={() => setShowLog(!showLog)}>
                            <Icon name="list" size={14} stroke={1.4} />
                            {showLog ? t('bench.hideConsole') : t('bench.showConsole')}
                        </button>
                    </div>
                </div>
            )}
            {error && <ErrorText error={error} />}
            {!showIntro && showLog && (
                <div className="section">
                    <LiveLog height={320} />
                </div>
            )}
        </div>
    )
}

function BenchIntro({ starting, step, onStart }: { starting: boolean; step: string; onStart: () => void }) {
    const t = useT()
    return (
        <div className="card crash warning bench-warn">
            <div className="crash__head">
                <Icon name="info" size={22} stroke={1.3} />
                <div className="crash__text">
                    <div className="crash__title">{t('bench.warnTitle')}</div>
                    <div className="crash__body">{t('bench.warnText')}</div>
                </div>
            </div>
            <div className="actions">
                <button className="sl-btn sl-btn--accent" onClick={onStart} disabled={starting}>
                    <Icon name="play" size={14} stroke={1.5} />
                    {starting ? step || t('bench.starting') : t('bench.start')}
                </button>
            </div>
        </div>
    )
}

function stateLabel(t: ReturnType<typeof useT>, s: BenchStatus | null, waiting: boolean, cancelled: boolean) {
    if (cancelled) return t('bench.state.cancelled')
    if (!s) return waiting ? t('bench.state.waiting') : t('bench.title')
    const key = `bench.state.${s.state}` as TextKey
    return ['opening', 'running', 'reopening', 'done', 'failed'].includes(s.state) ? t(key) : s.state
}

function BenchProgress({ status }: { status: BenchStatus }) {
    const t = useT()
    const done = status.state === 'done'
    const fraction = done ? 1 : status.parts > 0 ? Math.min(1, status.partIndex / status.parts) : 0
    return (
        <>
            <div className="bar bench-bar">
                <div className="bar__fill" style={{ width: `${fraction * 100}%` }} />
            </div>
            <dl className="kv bench-kv">
                <dt>{t('bench.mode')}</dt>
                <dd>{status.mode || t('bench.none')}</dd>
                <dt>{t('bench.part')}</dt>
                <dd>{status.parts > 0 ? `${status.part} · ${status.partIndex}/${status.parts}` : t('bench.none')}</dd>
                {status.modesLeft.length > 0 && (
                    <>
                        <dt>{t('bench.modesLeft')}</dt>
                        <dd>{status.modesLeft.join(', ')}</dd>
                    </>
                )}
                <dt>{t('bench.event')}</dt>
                <dd className="bench-kv__event">{status.event || t('bench.none')}</dd>
            </dl>
        </>
    )
}

function BenchResults({ state, status }: { state: AppState; status: BenchStatus }) {
    const t = useT()
    const [copied, setCopied] = useState(false)
    const fmt = (n: number) => (Number.isFinite(n) ? n.toFixed(1) : t('bench.none'))
    const copy = async () => {
        const head = `Stein benchmark ${status.session} · Stein Client ${state.version} · Stein ${state.run.stein ?? '?'}`
        const rows = status.results.map((r) => `${r.mode}: ${fmt(r.fps)} FPS, 1% low ${fmt(r.low1)}`)
        try {
            await navigator.clipboard.writeText([head, ...rows].join('\n'))
            setCopied(true)
            setTimeout(() => setCopied(false), 1500)
        } catch {
            // No clipboard access.
        }
    }
    return (
        <div className="bench-results">
            <table className="bench-table">
                <thead>
                    <tr>
                        <th>{t('bench.mode')}</th>
                        <th>{t('bench.avgFps')}</th>
                        <th>{t('bench.low1')}</th>
                    </tr>
                </thead>
                <tbody>
                    {status.results.map((r) => (
                        <tr key={r.mode}>
                            <td>{r.mode}</td>
                            <td>{fmt(r.fps)}</td>
                            <td>{fmt(r.low1)}</td>
                        </tr>
                    ))}
                </tbody>
            </table>
            <div className="actions">
                <button className="btn btn-ghost" onClick={copy}>
                    {copied ? t('bench.copied') : t('bench.copy')}
                </button>
            </div>
        </div>
    )
}
