/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

import { useEffect, useState } from 'react'

import { api, AppState, Change, ModWarning, News, onGame, onProgress, Progress, RunView } from '../api'
import { ErrorText } from '../components/ErrorText'
import { NoticeCard } from '../components/NoticeCard'
import { Logo } from '../ds/Brand'
import { Icon } from '../ds/Icon'
import { useLang, useT } from '../i18n'
import { issueText, mixinTexts } from '../mixinText'
import { previewBusy, previewError, previewWarnings } from '../preview'

/** The Play page: launch button, download progress, crash report, pending updates, notice and news. */
export function PlayPage({
    state,
    refresh,
    onLogin,
    crash,
    onDismissCrash,
}: {
    state: AppState
    refresh: () => void
    onLogin: () => void
    crash: number | null
    onDismissCrash: () => void
}) {
    const t = useT()
    const [progress, setProgress] = useState<Progress | null>(
        previewBusy ? { step: 'Baixando o Minecraft 1.8.9', done: 412, total: 770, detail: '' } : null,
    )
    const [busy, setBusy] = useState(previewBusy)
    const [error, setError] = useState(previewError)
    const [running, setRunning] = useState(state.running)
    // Mods the installed Loader may not run: the game stays closed until the player chooses.
    const [warnings, setWarnings] = useState<{ list: ModWarning[]; debug: boolean } | null>(
        previewWarnings.length ? { list: previewWarnings, debug: false } : null,
    )

    useEffect(() => {
        const un1 = onProgress(setProgress)
        const un2 = onGame((s) => {
            setRunning(s === 'running')
            refresh()
        })
        return () => {
            un1.then((f) => f())
            un2.then((f) => f())
        }
    }, [refresh])

    const play = async (debug = false, anyway = false) => {
        setError('')
        setWarnings(null)
        onDismissCrash()
        setBusy(true)
        try {
            const list = await api.play(debug, anyway)
            if (list.length > 0) setWarnings({ list, debug })
        } catch (e) {
            const msg = String(e)
            if (msg === 'login') {
                onLogin()
            } else {
                setError(msg)
            }
        } finally {
            setBusy(false)
            setProgress(null)
            refresh()
        }
    }

    const pct = progress && progress.total > 0 ? Math.min(100, (progress.done / progress.total) * 100) : 0
    return (
        <div className="page">
            <Hero state={state} />

            <div className="play">
                <button className="sl-btn sl-btn--accent sl-btn--lg" onClick={() => play()} disabled={busy || running}>
                    <Icon name="play" size={16} stroke={1.5} />
                    {running
                        ? t('play.inGame')
                        : busy
                          ? t('play.preparing')
                          : state.updates.length > 0
                            ? t('play.updateAndPlay')
                            : t('play.play')}
                </button>
                {busy && (
                    <>
                        <div className={'bar' + (progress && progress.total > 0 ? '' : ' bar--busy')}>
                            <div className="bar__fill" style={{ width: `${pct}%` }} />
                        </div>
                        <div className="status">
                            {progress?.step ?? t('play.checking')}
                            {progress && progress.total > 0 && progress.total > 100000
                                ? ` · ${t('play.ofMb', { done: (progress.done / 1048576).toFixed(0), total: (progress.total / 1048576).toFixed(0) })}`
                                : progress && progress.total > 0
                                ? ` · ${t('play.of', { done: progress.done, total: progress.total })}`
                                : ''}
                        </div>
                    </>
                )}
                {!busy && running && <div className="status">{t('play.gameOpen')}</div>}
                <RunSummary run={state.run} />
                {error && <ErrorText error={error} />}
            </div>

            {warnings && !busy && !running && (
                <ModWarningsCard
                    warnings={warnings.list}
                    onPlay={() => play(warnings.debug, true)}
                    onCancel={() => setWarnings(null)}
                />
            )}

            {crash !== null && !busy && !running && (
                <CrashCard
                    crash={crash}
                    state={state}
                    onRestart={() => play(true)}
                    onDismiss={onDismissCrash}
                    onError={setError}
                />
            )}

            {crash === null && !busy && state.updates.length > 0 && <UpdatesCard updates={state.updates} />}

            {crash === null && state.notice && <NoticeCard notice={state.notice} refresh={refresh} />}
            {crash === null && state.news && <NewsCard news={state.news} />}
        </div>
    )
}

/** What the next Play runs, in one quiet line under the button: Stein, Java, graphics and memory. */
function RunSummary({ run }: { run: RunView }) {
    const t = useT()
    const graphics = `Stein GFX · ${run.api === 'vulkan' ? 'Vulkan' : 'OpenGL'}`
    // The first column is the key: 'stein' carries the test tag.
    const items: [string, string, string][] = [
        ['stein', 'Stein', run.stein ?? '—'],
        // The game always runs on the bundled Java 25.
        ['java', 'Java', run.java ? run.java.split('.')[0] : '25'],
        ['graphics', t('play.graphics'), graphics],
        ['memory', t('play.memory'), `${run.memoryGb} GB`],
    ]
    return (
        <dl className="runinfo">
            {items.map(([id, k, v]) => (
                <div key={id} className="runinfo__item">
                    <dt>{k}</dt>
                    <dd>
                        {v}
                        {id === 'stein' && run.test && (
                            <span className="row__tag row__tag--test runinfo__tag">{t('play.test')}</span>
                        )}
                    </dd>
                </div>
            ))}
        </dl>
    )
}

/** The logo, the tagline and the install-state and mod-count tags (the versions are in the summary under Play). */
function Hero({ state }: { state: AppState }) {
    const t = useT()
    const enabled = state.mods.filter((m) => m.enabled).length
    return (
        <div className="hero">
            <Logo height={104} className="hero__logo" />
            <div>
                <div className="eyebrow">Minecraft 1.8.9</div>
                <p className="hero__lead">{t('play.tagline')}</p>
                <div className="tags">
                    <span className="sl-tag sl-tag--pill">
                        <span className={'sl-tag__dot' + (state.ready ? ' sl-tag__dot--live' : '')} />
                        {state.ready ? t('play.ready') : t('play.notInstalled')}
                    </span>
                    <span className="sl-tag sl-tag--pill sl-tag--ritual">
                        {t(enabled === 1 ? 'play.modsActive.one' : 'play.modsActive.many', { n: enabled })}
                    </span>
                </div>
            </div>
        </div>
    )
}

/** What to do after a crash: restart with the Stein logs, open the log, or ask on Discord. */
function CrashCard({
    crash,
    state,
    onRestart,
    onDismiss,
    onError,
}: {
    crash: number
    state: AppState
    onRestart: () => void
    onDismiss: () => void
    onError: (error: string) => void
}) {
    const t = useT()
    return (
        <div className="card crash" role="alert">
            <div className="crash__head">
                <Icon name="force" size={22} stroke={1.3} />
                <div className="crash__text">
                    <div className="crash__title">{t('play.crash.title')}</div>
                    <div className="crash__body">{t('play.crash.body')}</div>
                    <div className="crash__code">{t('play.crash.code', { code: crash })}</div>
                </div>
                <button className="crash__close" onClick={onDismiss} aria-label={t('common.closeNotice')}>
                    <Icon name="x" size={14} stroke={1.4} />
                </button>
            </div>
            <div className="actions">
                <button className="sl-btn sl-btn--accent" onClick={onRestart}>
                    <Icon name="restart" size={14} stroke={1.5} />
                    {t('play.crash.restart')}
                </button>
                <button className="btn btn-ghost" onClick={() => api.openCrashLog().catch((e) => onError(String(e)))}>
                    <Icon name="list" size={14} stroke={1.4} />
                    {t('play.crash.openLog')}
                </button>
                <button className="btn btn-ghost" onClick={() => api.openUrl(discordUrl(state))}>
                    {t('play.crash.discord')}
                </button>
            </div>
        </div>
    )
}

/** How many missing items each mod lists before "and N more". */
const MISSING_SHOWN = 4

/** How many mixin findings each mod lists before "and N more". */
const MIXINS_SHOWN = 3

/**
 * The check before the game opens found mods the installed Stein Loader may not run, or whose mixins aim at what Stein
 * rewrote or clash with another mod. It only warns: the player plays anyway or goes back to change a version.
 */
function ModWarningsCard({
    warnings,
    onPlay,
    onCancel,
}: {
    warnings: ModWarning[]
    onPlay: () => void
    onCancel: () => void
}) {
    const t = useT()
    const lang = useLang()
    const one = warnings.length === 1
    // Only mixin findings: the mods are not for another version, so the version text would be wrong.
    const onlyMixins = warnings.every((w) => w.missing.length === 0 && !w.reason)
    return (
        <div className="card crash" role="alert">
            <div className="crash__head">
                <Icon name="force" size={22} stroke={1.3} />
                <div className="crash__text">
                    <div className="crash__title">
                        {one
                            ? t('play.warn.titleOne', { name: warnings[0].name })
                            : t('play.warn.titleMany', { n: warnings.length })}
                    </div>
                    <div className="crash__body">
                        {onlyMixins
                            ? mixinTexts(lang).body[one ? 'one' : 'many']
                            : t(one ? 'play.warn.bodyOne' : 'play.warn.bodyMany')}
                    </div>
                    <ul className="mwarn">
                        {warnings.map((w) => (
                            <li key={w.modId}>
                                <span className="mwarn__name">
                                    {w.name} <span className="mono">v{w.version}</span>
                                </span>
                                {w.reason && <span className="mwarn__reason">{w.reason}</span>}
                                {w.missing.length > 0 && (
                                    <span className="mwarn__missing mono">
                                        {w.missing.slice(0, MISSING_SHOWN).join(' · ')}
                                        {w.missing.length > MISSING_SHOWN &&
                                            ` · ${t('play.warn.more', { n: w.missing.length - MISSING_SHOWN })}`}
                                    </span>
                                )}
                                {w.mixins.slice(0, MIXINS_SHOWN).map((i) => (
                                    <span key={`${i.code}:${i.mixin}:${i.target}:${i.other ?? ''}`} className={`mwarn__mixin${i.error ? ' mwarn__mixin--error' : ''}`}>
                                        {issueText(i, lang)}
                                        {i.hint && (
                                            <span className="mwarn__hint">
                                                {mixinTexts(lang).instead}: {i.hint}
                                            </span>
                                        )}
                                    </span>
                                ))}
                                {w.mixins.length > MIXINS_SHOWN && (
                                    <span className="mwarn__missing">
                                        {t('play.warn.more', { n: w.mixins.length - MIXINS_SHOWN })}
                                    </span>
                                )}
                            </li>
                        ))}
                    </ul>
                </div>
            </div>
            <div className="actions">
                <button className="sl-btn sl-btn--accent" onClick={onPlay}>
                    <Icon name="play" size={14} stroke={1.5} />
                    {t('play.warn.playAnyway')}
                </button>
                <button className="btn btn-ghost" onClick={onCancel}>
                    {t('common.back')}
                </button>
            </div>
        </div>
    )
}

/** What the next Play installs, updates or removes. */
function UpdatesCard({ updates }: { updates: Change[] }) {
    const t = useT()
    return (
        <div className="card updates">
            <div className="updates__head">
                <Icon name="down" size={18} stroke={1.4} />
                <div>
                    <div className="updates__title">{t('play.updates.title')}</div>
                    <div className="updates__text">{t('play.updates.text')}</div>
                </div>
            </div>
            <ul className="updates__list">
                {updates.map((u) => (
                    <li key={u.id}>
                        <span className="updates__name">
                            {u.name}
                            {u.thirdParty && <span className="row__tag">{t('play.updates.thirdParty')}</span>}
                        </span>
                        <span className="updates__change">
                            {u.to === null
                                ? t('play.updates.removed')
                                : u.from === null
                                  ? t('play.updates.installed', { version: u.to })
                                  : `v${u.from} → v${u.to}`}
                        </span>
                    </li>
                ))}
            </ul>
        </div>
    )
}

/** The news item from the official index. */
function NewsCard({ news }: { news: News }) {
    const t = useT()
    return (
        <div className="card news">
            <Icon name="star" size={20} stroke={1.3} style={{ color: 'var(--gold)' }} />
            <div className="news__text">
                <div className="news__title">{news.title}</div>
                <div className="news__body">{news.text}</div>
            </div>
            {news.url && (
                <button className="btn btn-ghost" onClick={() => api.openUrl(news.url)}>
                    {t('play.news.open')}
                </button>
            )}
        </div>
    )
}

/** The Stein Labs Discord: the registry's invite, then the news link when it is a Discord invite, then the built-in one. */
function discordUrl(state: AppState): string {
    const isDiscord = (url: string) => /^https:\/\/(discord\.gg|discord\.com)\//.test(url)
    const fromRegistry = state.links?.discord ?? ''
    const fromNews = state.news?.url ?? ''
    return isDiscord(fromRegistry) ? fromRegistry : isDiscord(fromNews) ? fromNews : 'https://discord.gg/MEHE9b5bjj'
}
