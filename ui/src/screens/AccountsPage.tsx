/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

import { useState } from 'react'

import { api, AppState } from '../api'
import { ErrorText } from '../components/ErrorText'
import { Head } from '../components/Head'
import { Icon } from '../ds/Icon'
import { useT } from '../i18n'
import { previewNickError, previewOffline } from '../preview'

/** The Accounts page (from the account at the bottom of the sidebar): who plays, and adding or removing an account. */
export function AccountsPage({ state, refresh, onAdd }: { state: AppState; refresh: () => void; onAdd: () => void }) {
    const t = useT()
    return (
        <div className="page">
            <div className="page__head">
                <div className="eyebrow">{t('accounts.title')}</div>
                <h1 className="page__title">{t('accounts.title')}</h1>
                <p className="page__lead">{t('accounts.lead')}</p>
            </div>
            <AccountsSection state={state} refresh={refresh} onAdd={onAdd} />
        </div>
    )
}

/** The accounts: switch, remove, add a Microsoft account or an offline nick. */
function AccountsSection({ state, refresh, onAdd }: { state: AppState; refresh: () => void; onAdd: () => void }) {
    const t = useT()
    const [offlineForm, setOfflineForm] = useState(previewOffline)
    const [nick, setNick] = useState(previewOffline ? 'jogador teste' : '')
    const [nickError, setNickError] = useState(previewNickError)
    const addOffline = async (e: React.FormEvent) => {
        e.preventDefault()
        setNickError('')
        try {
            await api.addOfflineAccount(nick)
            setNick('')
            setOfflineForm(false)
            refresh()
        } catch (err) {
            setNickError(String(err))
        }
    }
    const select = async (uuid: string) => {
        await api.selectAccount(uuid)
        refresh()
    }
    const remove = async (uuid: string) => {
        await api.removeAccount(uuid)
        refresh()
    }
    return (
        <div className="section">
            <div className="rows">
                {state.accounts.map((a) => (
                    <div className="row" key={a.uuid}>
                        <Head account={a} size={32} />
                        <div className="row__main">
                            <div className="row__title">
                                {a.name}
                                {a.offline && <span className="row__tag">{t('accounts.offlineTag')}</span>}
                            </div>
                            <div className="row__text">
                                {a.uuid === state.current
                                    ? t('accounts.inUse')
                                    : a.offline
                                      ? t('accounts.offlineAccount')
                                      : t('accounts.microsoftAccount')}
                            </div>
                        </div>
                        {a.uuid !== state.current && (
                            <button className="btn btn-ghost" onClick={() => select(a.uuid)}>
                                {t('accounts.use')}
                            </button>
                        )}
                        <button className="btn btn-danger" onClick={() => remove(a.uuid)} aria-label={t('accounts.remove')}>
                            <Icon name="logout" size={14} stroke={1.4} />
                        </button>
                    </div>
                ))}
            </div>
            {offlineForm ? (
                <OfflineForm
                    nick={nick}
                    setNick={setNick}
                    error={nickError}
                    onSubmit={addOffline}
                    onCancel={() => {
                        setOfflineForm(false)
                        setNickError('')
                    }}
                />
            ) : (
                <div className="actions">
                    <button className="btn btn-ghost" onClick={onAdd}>
                        <Icon name="plus" size={14} stroke={1.4} />
                        {t('accounts.addMicrosoft')}
                    </button>
                    {state.hasOwner && (
                        <button className="btn btn-ghost" onClick={() => setOfflineForm(true)}>
                            <Icon name="plus" size={14} stroke={1.4} />
                            {t('accounts.addOffline')}
                        </button>
                    )}
                </div>
            )}
            <p className="note">{t('accounts.offlineNote')}</p>
        </div>
    )
}

/** The form for a new offline account's nick. */
function OfflineForm({
    nick,
    setNick,
    error,
    onSubmit,
    onCancel,
}: {
    nick: string
    setNick: (nick: string) => void
    error: string
    onSubmit: (e: React.FormEvent) => void
    onCancel: () => void
}) {
    const t = useT()
    return (
        <form className="offline-form" onSubmit={onSubmit}>
            <input
                className="input"
                value={nick}
                onChange={(e) => setNick(e.target.value)}
                placeholder={t('accounts.nick')}
                maxLength={16}
                autoFocus
                spellCheck={false}
                aria-label={t('accounts.nickLabel')}
            />
            <button className="sl-btn sl-btn--accent" type="submit" disabled={nick.trim().length < 3}>
                {t('accounts.add')}
            </button>
            <button
                className="btn btn-ghost"
                type="button"
                onClick={onCancel}
            >
                {t('common.cancel')}
            </button>
            {error && <ErrorText error={error} />}
        </form>
    )
}

