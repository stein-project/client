/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

import { useState } from 'react'

import { api, AppState, GfxApi } from '../api'
import { ErrorText } from '../components/ErrorText'
import { ReportButton } from '../components/ReportButton'
import { SectionHead } from '../components/SectionHead'
import { Icon } from '../ds/Icon'
import { Lang, LangChoice, LANGS, systemLang, TextKey, useT } from '../i18n'
import { previewDev } from '../preview'

/** The Settings page: game options, test versions, help and diagnostics, the About section and the developer options. */
export function SettingsPage({
    state,
    refresh,
    onBench,
    benchActive,
}: {
    state: AppState
    refresh: () => void
    /** Opens the Benchmark page. */
    onBench: () => void
    benchActive: boolean
}) {
    const t = useT()
    return (
        <div className="page">
            <div className="page__head">
                <div className="eyebrow">IV · {t('settings.title')}</div>
                <h1 className="page__title">{t('settings.title')}</h1>
            </div>
            <GameSection state={state} refresh={refresh} />
            <TestSection state={state} refresh={refresh} />
            <HelpSection state={state} refresh={refresh} onBench={onBench} benchActive={benchActive} />
            <AboutSection state={state} />
            <DevSection state={state} refresh={refresh} />
        </div>
    )
}

/**
 * "Versões de teste": the newest test versions (release candidates) of the Stein and of the mods, installed on their
 * own on the next Play. Off: back to the stable ones.
 */
function TestSection({ state, refresh }: { state: AppState; refresh: () => void }) {
    const t = useT()
    const [error, setError] = useState('')
    const toggle = async () => {
        setError('')
        try {
            await api.setTestVersions(!state.testVersions)
        } catch (err) {
            setError(String(err))
        }
        refresh()
    }
    return (
        <div className="section">
            <SectionHead n="II" label={t('settings.updates')} />
            <div className="rows">
                <div className="row">
                    <div className="row__main">
                        <div className="row__title">
                            {t('settings.testVersions')}
                            {state.testPack && (
                                <span className="row__tag row__tag--test">
                                    {t('settings.testInUse', { version: state.testPack })}
                                </span>
                            )}
                        </div>
                        <div className="row__text">{t('settings.testVersionsText')}</div>
                    </div>
                    <button
                        className={'toggle' + (state.testVersions ? ' toggle--on' : '')}
                        onClick={toggle}
                        aria-label={t('settings.testVersions')}
                    />
                </div>
            </div>
            {error && <ErrorText error={error} />}
        </div>
    )
}

/** Each language by its own name: a player who cannot read the current one still finds theirs. */
const LANG_NAMES: Record<Lang, string> = { pt_BR: 'Português (Brasil)', en_US: 'English', es_ES: 'Español' }

/** The game options, the launcher language and the folder shortcuts. */
function GameSection({ state, refresh }: { state: AppState; refresh: () => void }) {
    const t = useT()
    const closeOnPlay = async () => {
        await api.setCloseOnPlay(!state.closeOnPlay)
        refresh()
    }
    const pickApi = async (value: GfxApi) => {
        if (value === state.gfxApi) return
        await api.setGfxApi(value)
        refresh()
    }
    const pickLang = async (value: LangChoice) => {
        await api.setLanguage(value)
        refresh()
    }
    return (
        <div className="section">
            <SectionHead n="I" label={t('settings.game')} />
            <div className="rows">
                <div className="row">
                    <div className="row__main">
                        <div className="row__title">{t('settings.closeOnPlay')}</div>
                        <div className="row__text">{t('settings.closeOnPlayText')}</div>
                    </div>
                    <button
                        className={'toggle' + (state.closeOnPlay ? ' toggle--on' : '')}
                        onClick={closeOnPlay}
                        aria-label={t('settings.closeOnPlay')}
                    />
                </div>
                <div className="row">
                    <div className="row__main">
                        <div className="row__title">{t('settings.gfxApi')}</div>
                        <div className="row__text">{t('settings.gfxApiText')}</div>
                    </div>
                    <div className="seg" role="radiogroup" aria-label={t('settings.gfxApi')}>
                        {(['opengl', 'vulkan'] as const).map((value) => (
                            <button
                                key={value}
                                role="radio"
                                aria-checked={state.gfxApi === value}
                                className={'seg__opt' + (state.gfxApi === value ? ' seg__opt--on' : '')}
                                onClick={() => pickApi(value)}
                            >
                                {value === 'vulkan' ? 'Vulkan' : 'OpenGL'}
                            </button>
                        ))}
                    </div>
                </div>
                <div className="row">
                    <div className="row__main">
                        <div className="row__title">{t('settings.language')}</div>
                        <div className="row__text">
                            {t('settings.languageText', { lang: LANG_NAMES[systemLang()] })}
                        </div>
                    </div>
                    <select
                        className="input vpick__select"
                        value={state.language}
                        onChange={(e) => pickLang(e.target.value as LangChoice)}
                        aria-label={t('settings.language')}
                    >
                        <option value="auto">{t('settings.languageAuto')}</option>
                        {LANGS.map((l) => (
                            <option key={l} value={l}>
                                {LANG_NAMES[l]}
                            </option>
                        ))}
                    </select>
                </div>
            </div>
            <div className="actions">
                <button className="btn btn-ghost" onClick={() => api.openPath('game')}>
                    <Icon name="folder" size={14} stroke={1.4} />
                    {t('settings.gameFolder')}
                </button>
                <button className="btn btn-ghost" onClick={() => api.openPath('screenshots')}>
                    <Icon name="cards" size={14} stroke={1.4} />
                    {t('settings.screenshots')}
                </button>
                <button className="btn btn-ghost" onClick={() => api.openPath('logs')}>
                    <Icon name="list" size={14} stroke={1.4} />
                    {t('settings.openLogs')}
                </button>
            </div>
        </div>
    )
}

/** Diagnostic mode, the benchmark and the report: what a player uses when someone is helping them. */
function HelpSection({
    state,
    refresh,
    onBench,
    benchActive,
}: {
    state: AppState
    refresh: () => void
    onBench: () => void
    benchActive: boolean
}) {
    const t = useT()
    const diagnostic = async () => {
        await api.setDiagnostic(!state.diagnostic)
        refresh()
    }
    return (
        <div className="section">
            <SectionHead n="III" label={t('settings.help')} />
            <div className="rows">
                <div className="row">
                    <div className="row__main">
                        <div className="row__title">{t('settings.diagnostic')}</div>
                        <div className="row__text">{t('settings.diagnosticText')}</div>
                    </div>
                    <button
                        className={'toggle' + (state.diagnostic ? ' toggle--on' : '')}
                        onClick={diagnostic}
                        aria-label={t('settings.diagnostic')}
                    />
                </div>
                <div className="row">
                    <div className="row__main">
                        <div className="row__title">{t('settings.bench')}</div>
                        <div className="row__text">{t('settings.benchText')}</div>
                    </div>
                    <button className="btn btn-ghost" onClick={onBench} disabled={state.running && !benchActive}>
                        {benchActive ? t('settings.benchShow') : t('settings.benchRun')}
                    </button>
                </div>
                <div className="row">
                    <div className="row__main">
                        <div className="row__title">{t('settings.report')}</div>
                        <div className="row__text">{t('settings.reportText')}</div>
                    </div>
                </div>
            </div>
            <div className="actions">
                <ReportButton />
                <button className="btn btn-ghost" onClick={() => api.openPath('launcherlogs')}>
                    <Icon name="list" size={14} stroke={1.4} />
                    {t('settings.launcherLogs')}
                </button>
            </div>
        </div>
    )
}

/** What each Stein log topic is, by the key the game stores it under. */
const LOG_TOPICS: Record<string, { title: TextKey; text: TextKey }> = {
    rede: { title: 'settings.topic.rede', text: 'settings.topic.redeText' },
    desempenho: { title: 'settings.topic.desempenho', text: 'settings.topic.desempenhoText' },
    render: { title: 'settings.topic.render', text: 'settings.topic.renderText' },
}

const DEV_OPEN_KEY = 'stein.devOptions'

/**
 * Developer options, closed by default: the Stein log topics (the same switches as the Log tab of the Stein Loader
 * menu in the game, kept in the same file) and extra Java arguments for the game.
 */
function DevSection({ state, refresh }: { state: AppState; refresh: () => void }) {
    const t = useT()
    const [open, setOpen] = useState(() => previewDev || localStorage.getItem(DEV_OPEN_KEY) === '1')
    const [args, setArgs] = useState(state.jvmArgs)
    const [error, setError] = useState('')
    const toggleOpen = () => {
        localStorage.setItem(DEV_OPEN_KEY, open ? '0' : '1')
        setOpen(!open)
    }
    const topic = async (key: string, on: boolean) => {
        setError('')
        try {
            await api.setLogTopic(key, on)
        } catch (err) {
            setError(String(err))
        }
        refresh()
    }
    const saveArgs = async () => {
        setError('')
        try {
            await api.setJvmArgs(args)
        } catch (err) {
            setError(String(err))
        }
        refresh()
    }
    const title = (key: string) => (LOG_TOPICS[key] ? t(LOG_TOPICS[key].title) : key)
    return (
        <div className="section">
            <SectionHead n="V" label={t('settings.dev')} />
            {!open ? (
                <div className="actions">
                    <button className="btn btn-ghost" onClick={toggleOpen}>
                        {t('settings.devShow')}
                    </button>
                </div>
            ) : (
                <>
                    <div className="rows">
                        {state.logTopics.map((tp) => (
                            <div className="row" key={tp.key}>
                                <div className="row__main">
                                    <div className="row__title">{title(tp.key)}</div>
                                    <div className="row__text">{LOG_TOPICS[tp.key] ? t(LOG_TOPICS[tp.key].text) : ''}</div>
                                </div>
                                <button
                                    className={'toggle' + (tp.on ? ' toggle--on' : '')}
                                    onClick={() => topic(tp.key, !tp.on)}
                                    disabled={state.running}
                                    aria-label={title(tp.key)}
                                />
                            </div>
                        ))}
                    </div>
                    <p className="note">{state.running ? t('settings.topicsRunning') : t('settings.topicsNote')}</p>
                    <div className="dev-args">
                        <div className="row__title">{t('settings.jvmArgs')}</div>
                        <textarea
                            className="input source-form__text"
                            value={args}
                            onChange={(e) => setArgs(e.target.value)}
                            placeholder="-Dsteinbridge.gfx.gpuHeldItem=false"
                            rows={2}
                            spellCheck={false}
                            aria-label={t('settings.jvmArgsLabel')}
                        />
                    </div>
                    <p className="note">{t('settings.jvmArgsNote')}</p>
                    {error && <ErrorText error={error} />}
                    <div className="actions">
                        <button className="sl-btn sl-btn--accent" onClick={saveArgs} disabled={args === state.jvmArgs}>
                            {t('settings.saveArgs')}
                        </button>
                        <button className="btn btn-ghost" onClick={() => api.openPath('steinlogs')}>
                            <Icon name="folder" size={14} stroke={1.4} />
                            {t('settings.steinLogs')}
                        </button>
                        <button className="btn btn-ghost" onClick={toggleOpen}>
                            {t('settings.devHide')}
                        </button>
                    </div>
                </>
            )}
        </div>
    )
}

/** Versions and the folder in use. */
function AboutSection({ state }: { state: AppState }) {
    const t = useT()
    return (
        <div className="section">
            <SectionHead n="IV" label={t('settings.about')} />
            <dl className="kv">
                <dt>Stein Client</dt>
                <dd>v{state.version}</dd>
                <dt>Stein Loader</dt>
                <dd>{state.loader ?? t('settings.notInstalled')}</dd>
                {state.bridgeVersion && state.loaderLibrary && (
                    <>
                        <dt>{t('settings.components')}</dt>
                        <dd>
                            Stein Bridge {state.bridgeVersion} · Loader {state.loaderLibrary}
                        </dd>
                    </>
                )}
                <dt>{t('settings.folder')}</dt>
                <dd>
                    {state.dir}
                    {state.portable ? t('settings.portable') : ''}
                </dd>
            </dl>
        </div>
    )
}
