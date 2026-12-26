/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

import { useState } from 'react'

import { api, AppState, ModView, Source, SourcePreview } from '../api'
import { ErrorText } from '../components/ErrorText'
import { NoticeCard } from '../components/NoticeCard'
import { SectionHead } from '../components/SectionHead'
import { Icon } from '../ds/Icon'
import { useT } from '../i18n'

/** Whether the official mod index has loaded. */
export type IndexStatus = 'loading' | 'ok' | 'offline'

/** What a mod row can do: turn the mod on or off. */
type RowActions = {
    onToggle: (id: string, enabled: boolean) => void
}

/** One mod with its version, pending change, version picker and on/off toggle. */
function ModRow({ m, onToggle }: { m: ModView } & RowActions) {
    const t = useT()
    const blocked = m.enabled && m.needsLoader !== null
    return (
        <div className="row">
            <div className="row__main">
                <div className="row__title">
                    {m.name}
                    <span className="mono">v{m.installedVersion ?? m.version}</span>
                    {m.test && <span className="row__tag row__tag--test">{t('mods.test')}</span>}
                    {blocked ? (
                        <span className="row__tag row__tag--warn">{t('mods.incompatible')}</span>
                    ) : (
                        <>
                            {m.enabled && !m.installedVersion && <span className="row__tag">{t('mods.willInstall')}</span>}
                            {m.enabled && m.installedVersion && m.installedVersion !== m.version && (
                                <span className="row__tag row__tag--update">
                                    {t(m.older ? 'mods.goesBackTo' : 'mods.updatesTo', { version: m.version })}
                                </span>
                            )}
                        </>
                    )}
                    {!m.enabled && m.installedVersion && <span className="row__tag">{t('mods.willRemove')}</span>}
                </div>
                <div className="row__text">
                    {blocked
                        ? t('mods.blocked')
                        : m.description}
                </div>
            </div>
            <button
                className={'toggle' + (m.enabled ? ' toggle--on' : '')}
                onClick={() => onToggle(m.id, !m.enabled)}
                aria-label={m.enabled ? t('mods.turnOff') : t('mods.turnOn')}
            />
        </div>
    )
}

/** The host of a URL (what the safety warning shows). */
function hostOf(url: string): string {
    return url.split('://')[1]?.split('/')[0] ?? url
}

/** The Mods page: official mods, third-party sources, and the add-source flow with its safety warning. */
export function ModsPage({
    state,
    refresh,
    index,
}: {
    state: AppState
    refresh: () => void
    index: IndexStatus
}) {
    const t = useT()
    const toggle = async (id: string, enabled: boolean) => {
        await api.setMod(id, enabled)
        refresh()
    }
    const actions: RowActions = { onToggle: toggle }
    const official = state.mods.filter((m) => !m.thirdParty)
    // Pasting a source: the raw text, the parsed source (for the warning) and whether a request is in flight.
    const [pasting, setPasting] = useState(false)
    const [text, setText] = useState('')
    const [preview, setPreview] = useState<SourcePreview | null>(null)
    const [working, setWorking] = useState(false)
    const [error, setError] = useState('')
    // Removing a source needs a second click to confirm.
    const [removing, setRemoving] = useState<string | null>(null)
    const closeForm = () => {
        setPasting(false)
        setText('')
        setPreview(null)
        setError('')
    }
    const run = async (f: () => Promise<void>) => {
        setError('')
        setWorking(true)
        try {
            await f()
        } catch (e) {
            setError(String(e))
        } finally {
            setWorking(false)
        }
    }
    const read = () => run(async () => setPreview(await api.inspectSource(text)))
    const add = () =>
        run(async () => {
            await api.addSource(preview!.url)
            closeForm()
            refresh()
        })
    const remove = (url: string) =>
        run(async () => {
            await api.removeSource(url)
            setRemoving(null)
            refresh()
        })
    return (
        <div className="page">
            <div className="page__head">
                <div className="eyebrow">II · Mods</div>
                <h1 className="page__title">Mods</h1>
                <p className="page__lead">{t('mods.lead')}</p>
            </div>

            <OfficialSection mods={official} index={index} actions={actions} />

            <div className="section">
                <SectionHead n="II" label={t('mods.extras')} />
                {state.notice && <NoticeCard notice={state.notice} refresh={refresh} />}
                {state.sources.length === 0 && !pasting && (
                    <p className="note">{t('mods.extrasNote')}</p>
                )}
                {state.sources.map((s) => (
                    <SourceCard
                        key={s.url}
                        s={s}
                        mods={state.mods.filter((m) => m.thirdParty && m.source === s.url)}
                        index={index}
                        removing={removing === s.url}
                        working={working}
                        onAskRemove={() => setRemoving(s.url)}
                        onCancelRemove={() => setRemoving(null)}
                        onRemove={() => remove(s.url)}
                        actions={actions}
                    />
                ))}

                {pasting && !preview && (
                    <SourceForm text={text} setText={setText} working={working} onRead={read} onCancel={closeForm} />
                )}

                {preview && <SourceWarning preview={preview} working={working} onAdd={add} onCancel={closeForm} />}

                {error && <ErrorText error={error} />}

                <div className="actions">
                    {!pasting && (
                        <button className="btn btn-ghost" onClick={() => setPasting(true)}>
                            <Icon name="plus" size={14} stroke={1.4} />
                            {t('mods.addSource')}
                        </button>
                    )}
                    <button className="btn btn-ghost" onClick={() => api.openPath('mods')}>
                        <Icon name="folder" size={14} stroke={1.4} />
                        {t('mods.folder')}
                    </button>
                </div>
                <p className="note">{t('mods.looseFile')}</p>
            </div>
        </div>
    )
}

/** The official mods, or why the list is not there yet. */
function OfficialSection({ mods, index, actions }: { mods: ModView[]; index: IndexStatus; actions: RowActions }) {
    const t = useT()
    return (
        <div className="section">
            <SectionHead n="I" label={t('mods.official')} />
            {mods.length === 0 ? (
                <p className="note">
                    {index === 'loading' ? t('mods.loading') : t('mods.loadFailed')}
                </p>
            ) : (
                <div className="rows">
                    {mods.map((m) => (
                        <ModRow key={m.id} m={m} {...actions} />
                    ))}
                </div>
            )}
        </div>
    )
}

/** A third-party source: its name, author and host, the remove button (with confirmation) and its mods. */
function SourceCard({
    s,
    mods,
    index,
    removing,
    working,
    onAskRemove,
    onCancelRemove,
    onRemove,
    actions,
}: {
    s: Source
    mods: ModView[]
    index: IndexStatus
    removing: boolean
    working: boolean
    onAskRemove: () => void
    onCancelRemove: () => void
    onRemove: () => void
    actions: RowActions
}) {
    const t = useT()
    // A single-mod source named after its mod: the mod row already shows the name, so don't repeat it.
    const same = mods.length === 1 && mods[0].name.toLowerCase() === s.name.toLowerCase()
    return (
        <div className="source">
            <div className="source__head">
                <div className="source__id">
                    {!same && <span className="source__name">{s.name || hostOf(s.url)}</span>}
                    {s.author && (
                        <span className="source__author">
                            {same ? `${s.name} · ${t('mods.by', { author: s.author })}` : t('mods.by', { author: s.author })}
                        </span>
                    )}
                    <span className="source__host">{hostOf(s.url)}</span>
                </div>
                {removing ? (
                    <>
                        <button className="btn btn-danger" disabled={working} onClick={onRemove}>
                            {t('mods.removeSource')}
                        </button>
                        <button className="btn btn-ghost" onClick={onCancelRemove}>
                            {t('common.cancel')}
                        </button>
                    </>
                ) : (
                    <button className="btn btn-ghost" onClick={onAskRemove} aria-label={t('mods.removeSource')}>
                        <Icon name="trash" size={14} stroke={1.4} />
                    </button>
                )}
            </div>
            {removing && (
                <p className="note">{t('mods.removeNote')}</p>
            )}
            {mods.length === 0 ? (
                <p className="note">{index === 'loading' ? t('mods.readingSource') : t('mods.sourceFailed')}</p>
            ) : (
                <div className="rows">
                    {mods.map((m) => (
                        <ModRow key={m.id} m={m} {...actions} />
                    ))}
                </div>
            )}
        </div>
    )
}

/** The box where the player pastes a source's link or JSON. */
function SourceForm({
    text,
    setText,
    working,
    onRead,
    onCancel,
}: {
    text: string
    setText: (text: string) => void
    working: boolean
    onRead: () => void
    onCancel: () => void
}) {
    const t = useT()
    return (
        <div className="source-form">
            <textarea
                className="input source-form__text"
                value={text}
                onChange={(e) => setText(e.target.value)}
                placeholder={t('mods.sourcePlaceholder')}
                rows={3}
                autoFocus
                spellCheck={false}
                aria-label={t('mods.sourceLabel')}
            />
            <div className="actions">
                <button className="sl-btn sl-btn--accent" disabled={working || !text.trim()} onClick={onRead}>
                    {working ? t('mods.reading') : t('mods.read')}
                </button>
                <button className="btn btn-ghost" onClick={onCancel}>
                    {t('common.cancel')}
                </button>
            </div>
        </div>
    )
}

/** The safety warning shown before a third-party source is added, with what it offers. */
function SourceWarning({
    preview,
    working,
    onAdd,
    onCancel,
}: {
    preview: SourcePreview
    working: boolean
    onAdd: () => void
    onCancel: () => void
}) {
    const t = useT()
    return (
        <div className="card crash warning" role="alert">
            <div className="crash__head">
                <Icon name="shield" size={22} stroke={1.3} />
                <div className="crash__text">
                    <div className="crash__title">{t('mods.warn.title')}</div>
                    <div className="crash__body">{t('mods.warn.body')}</div>
                    <dl className="kv warning__kv">
                        <dt>{t('mods.warn.source')}</dt>
                        <dd>{preview.name || '—'}</dd>
                        <dt>{t('mods.warn.author')}</dt>
                        <dd>{preview.author || t('mods.warn.noAuthor')}</dd>
                        <dt>{t('mods.warn.from')}</dt>
                        <dd>{preview.host}</dd>
                        <dt>Mods</dt>
                        <dd>{preview.mods.map((m) => `${m.name} v${m.version}`).join(', ')}</dd>
                    </dl>
                </div>
            </div>
            <div className="actions">
                <button className="sl-btn sl-btn--accent" disabled={working} onClick={onAdd}>
                    {working ? t('mods.warn.adding') : t('mods.warn.add')}
                </button>
                {preview.homepage && (
                    <button className="btn btn-ghost" onClick={() => api.openUrl(preview.homepage)}>
                        {t('mods.warn.homepage')}
                    </button>
                )}
                <button className="btn btn-ghost" onClick={onCancel}>
                    {t('common.cancel')}
                </button>
            </div>
        </div>
    )
}
