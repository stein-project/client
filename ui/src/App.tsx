/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

import { useCallback, useEffect, useMemo, useRef, useState } from 'react'

import { Account, api, AppState, onGame, onSelfUpdate } from './api'
import { Head } from './components/Head'
import { Window } from './components/Window'
import { Logo, Monogram } from './ds/Brand'
import { Icon, IconName } from './ds/Icon'
import { LangContext, resolveLang, TextKey, translate, useT } from './i18n'
import { previewCrash, previewPage } from './preview'
import { AccountsPage } from './screens/AccountsPage'
import { BenchPage } from './screens/BenchPage'
import { ChangelogPage } from './screens/ChangelogPage'
import { ConsolePage } from './screens/ConsolePage'
import { Login } from './screens/Login'
import { IndexStatus, ModsPage } from './screens/ModsPage'
import { PlayPage } from './screens/PlayPage'
import { SettingsPage } from './screens/SettingsPage'

type Page = 'play' | 'mods' | 'settings' | 'changelog' | 'accounts' | 'console' | 'bench'

/**
 * The sidebar pages, numbered like the page headings (ModsPage "II", ChangelogPage "III", SettingsPage "IV",
 * ConsolePage "V"). Mods reads the same in every language.
 */
const NAV: { id: Page; label: TextKey | null; idx: string; icon: IconName }[] = [
    { id: 'play', label: 'play.play', idx: 'I', icon: 'play' },
    { id: 'mods', label: null, idx: 'II', icon: 'layers' },
    { id: 'changelog', label: 'changelog.title', idx: 'III', icon: 'list' },
    { id: 'settings', label: 'app.nav.settings', idx: 'IV', icon: 'gear' },
    { id: 'console', label: 'app.nav.console', idx: 'V', icon: 'cards' },
]

/** The interface in the language the player chose (or the system's), applied at once when the choice changes. */
export function App() {
    const [language, setLanguage] = useState<string | null>(null)
    const lang = resolveLang(language)
    const value = useMemo(() => ({ lang, t: (k: TextKey, v?: Record<string, string | number>) => translate(lang, k, v) }), [lang])
    useEffect(() => {
        // The launcher's own texts (progress, errors, release notes) and the installer follow the same language.
        api.useLanguage(lang).catch(() => {})
        document.documentElement.lang = lang.replace('_', '-')
    }, [lang])
    return (
        <LangContext.Provider value={value}>
            <Shell onLanguage={setLanguage} />
        </LangContext.Provider>
    )
}

function Shell({ onLanguage }: { onLanguage: (choice: string) => void }) {
    const t = useT()
    const [state, setState] = useState<AppState | null>(null)
    const [page, setPage] = useState<Page>(previewPage)
    const [adding, setAdding] = useState(false)
    const [index, setIndex] = useState<IndexStatus>('loading')
    // The last crash (the game's exit code), kept until the player dismisses the notice or plays again.
    const [crash, setCrash] = useState<number | null>(previewCrash)
    // A new launcher version: the launcher swaps its own executable and relaunches itself already updated.
    const [selfUpdate, setSelfUpdate] = useState<string | null>(null)
    // A benchmark started from here and not finished: the crash notice must not take the player off its page.
    const [benchActive, setBenchActive] = useState(false)
    const benchRef = useRef(false)
    benchRef.current = benchActive
    useEffect(() => {
        // An empty version means the update failed and the launcher carries on with the current one.
        const un = onSelfUpdate((v) => setSelfUpdate(v || null))
        return () => {
            un.then((f) => f())
        }
    }, [])
    const refresh = useCallback(
        () =>
            api.state().then((s) => {
                setState(s)
                onLanguage(s.language)
            }),
        [onLanguage],
    )

    useEffect(() => {
        refresh()
        // Always fetch the latest official mod list: it is what lets the player pick mods before installing.
        api.loadIndex()
            .then(() => setIndex('ok'))
            .catch(() => setIndex('offline'))
            .finally(refresh)
        const un = onGame((s) => {
            if (s.startsWith('crashed')) {
                setCrash(Number(s.slice('crashed:'.length)) || -1)
                setAdding(false)
                if (!benchRef.current) setPage('play')
            } else if (s === 'running') {
                setCrash(null)
            }
        })
        return () => {
            un.then((f) => f())
        }
    }, [refresh])

    if (selfUpdate) {
        return (
            <Window version={state?.version ?? ''}>
                <div className="login">
                    <div className="login__card">
                        <Logo height={80} className="login__logo" />
                        <p className="login__lead login__update">{t('app.updating', { version: selfUpdate })}</p>
                    </div>
                </div>
            </Window>
        )
    }
    if (!state) {
        return <Window version="" />
    }
    const current = state.accounts.find((a) => a.uuid === state.current) ?? null
    if (!state.hasOwner || !current || adding) {
        return (
            <Window version={state.version}>
                <Login
                    canCancel={state.hasOwner && !!current}
                    onDone={() => {
                        setAdding(false)
                        refresh()
                    }}
                    onCancel={() => setAdding(false)}
                />
            </Window>
        )
    }
    return (
        <Window version={state.version} portable={state.portable}>
            <div className="shell">
                <Sidebar
                    page={page}
                    setPage={setPage}
                    current={current}
                    diagnostic={state.diagnostic}
                    benchActive={benchActive}
                />
                <main className="main">
                    {/* Always mounted (only hidden) so downloads and progress survive switching tabs and back. */}
                    <div style={{ display: page === 'play' ? 'contents' : 'none' }}>
                        <PlayPage
                            state={state}
                            refresh={refresh}
                            onLogin={() => setAdding(true)}
                            crash={crash}
                            onDismissCrash={() => setCrash(null)}
                        />
                    </div>
                    {page === 'mods' && <ModsPage state={state} refresh={refresh} index={index} />}
                    {page === 'settings' && (
                        <SettingsPage
                            state={state}
                            refresh={refresh}
                            onBench={() => setPage('bench')}
                            benchActive={benchActive}
                        />
                    )}
                    {page === 'console' && <ConsolePage />}
                    {page === 'bench' && <BenchPage state={state} active={benchActive} setActive={setBenchActive} />}
                    {page === 'changelog' && <ChangelogPage state={state} />}
                    {page === 'accounts' && (
                        <AccountsPage state={state} refresh={refresh} onAdd={() => setAdding(true)} />
                    )}
                </main>
            </div>
        </Window>
    )
}

/** The sidebar: wordmark, page navigation, what is running in the background and the account in use. */
function Sidebar({
    page,
    setPage,
    current,
    diagnostic,
    benchActive,
}: {
    page: Page
    setPage: (page: Page) => void
    current: Account
    diagnostic: boolean
    benchActive: boolean
}) {
    const t = useT()
    return (
        <aside className="sidebar">
            <div className="wordmark">
                <Monogram size={42} />
                <div>
                    <div className="wordmark__name">Stein Client</div>
                    <div className="eyebrow wordmark__sub">Minecraft 1.8.9</div>
                </div>
            </div>
            <nav className="nav">
                {NAV.map((n) => (
                    <button
                        key={n.id}
                        className={'nav__item' + (page === n.id ? ' nav__item--active' : '')}
                        onClick={() => setPage(n.id)}
                    >
                        <Icon name={n.icon} size={18} stroke={1.3} />
                        <span className="nav__label">{n.label ? t(n.label) : 'Mods'}</span>
                        <span className="nav__idx">{n.idx}</span>
                    </button>
                ))}
            </nav>
            <div className="flags">
                {benchActive && (
                    <button className="flag flag--live" onClick={() => setPage('bench')}>
                        <span className="flag__dot" />
                        {t('app.benchRunning')}
                    </button>
                )}
                {diagnostic && (
                    <button className="flag" onClick={() => setPage('settings')} title={t('app.diagnosticHint')}>
                        <span className="flag__dot" />
                        {t('app.diagnostic')}
                    </button>
                )}
            </div>
            <div className="who">
                <div className="who__row">
                    <Head account={current} />
                    <div style={{ minWidth: 0, lineHeight: 1.25 }}>
                        <div className="who__name">{current.name}</div>
                        <div className="who__kind">{current.offline ? t('app.offline') : t('app.microsoft')}</div>
                    </div>
                </div>
                <button
                    className={'btn btn-ghost' + (page === 'accounts' ? ' who__btn--on' : '')}
                    style={{ width: '100%' }}
                    onClick={() => setPage('accounts')}
                >
                    {t('app.accounts')}
                </button>
            </div>
        </aside>
    )
}
