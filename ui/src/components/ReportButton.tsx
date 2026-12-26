/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

import { useState } from 'react'

import { api } from '../api'
import { Icon } from '../ds/Icon'
import { useT } from '../i18n'
import { ErrorText } from './ErrorText'

/** "Generate report": packs the logs into one zip and shows it in the file manager. */
export function ReportButton() {
    const t = useT()
    const [busy, setBusy] = useState(false)
    const [done, setDone] = useState('')
    const [error, setError] = useState('')
    const make = async () => {
        setBusy(true)
        setError('')
        setDone('')
        try {
            setDone(await api.makeReport())
        } catch (e) {
            setError(String(e))
        }
        setBusy(false)
    }
    return (
        <>
            <button className="btn btn-ghost" onClick={make} disabled={busy}>
                <Icon name="down" size={14} stroke={1.4} />
                {busy ? t('settings.reportMaking') : t('settings.reportMake')}
            </button>
            {done && <p className="note report-done">{t('settings.reportDone', { path: done })}</p>}
            {error && <ErrorText error={error} />}
        </>
    )
}
