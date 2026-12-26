/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react'

import { useT } from '../i18n'
import { classify, LevelFilter, passesLevel, tagsOf } from '../logLines'

/** Every line is one row of this height (no wrapping), so only the rows on screen are drawn. */
const ROW = 18
const OVERSCAN = 30

/**
 * A log with colours by level, filters by level and tag, search, Copy and auto-scroll that pauses while the player
 * reads further up. Only the visible rows are in the page: a session can have tens of thousands of lines.
 */
export function LogView({
    lines,
    dropped = 0,
    empty,
    follow = true,
    height = 460,
}: {
    lines: string[]
    /** Older lines left out (shown in the counter). */
    dropped?: number
    /** What to show with no lines. */
    empty: string
    /** Keep at the end as lines arrive (live logs). */
    follow?: boolean
    height?: number
}) {
    const t = useT()
    const [level, setLevel] = useState<LevelFilter>('all')
    const [tag, setTag] = useState('')
    const [query, setQuery] = useState('')
    const [copied, setCopied] = useState(false)
    const infos = useMemo(() => classify(lines), [lines])
    const tags = useMemo(() => tagsOf(infos), [infos])
    const shown = useMemo(() => {
        const q = query.trim().toLowerCase()
        const out: number[] = []
        for (let i = 0; i < lines.length; i++) {
            const info = infos[i]
            if (!passesLevel(info.level, level)) continue
            if (tag && info.tag !== tag) continue
            if (q && !lines[i].toLowerCase().includes(q)) continue
            out.push(i)
        }
        return out
    }, [lines, infos, level, tag, query])

    const box = useRef<HTMLDivElement>(null)
    const [top, setTop] = useState(0)
    const [atEnd, setAtEnd] = useState(true)
    const onScroll = () => {
        const el = box.current
        if (!el) return
        setTop(el.scrollTop)
        setAtEnd(el.scrollHeight - el.scrollTop - el.clientHeight < ROW)
    }
    const toEnd = () => {
        const el = box.current
        if (el) el.scrollTop = el.scrollHeight
        setAtEnd(true)
    }
    useLayoutEffect(() => {
        if (follow && atEnd) toEnd()
    }, [shown, follow])
    useEffect(() => setTop(box.current?.scrollTop ?? 0), [shown])

    const first = Math.max(0, Math.floor(top / ROW) - OVERSCAN)
    const last = Math.min(shown.length, Math.ceil((top + height) / ROW) + OVERSCAN)
    const copy = async () => {
        try {
            await navigator.clipboard.writeText(shown.map((i) => lines[i]).join('\n'))
            setCopied(true)
            setTimeout(() => setCopied(false), 1500)
        } catch {
            // No clipboard access: nothing to do.
        }
    }
    const levels: [LevelFilter, string][] = [
        ['all', t('console.levelAll')],
        ['warn', t('console.levelWarn')],
        ['error', t('console.levelError')],
    ]
    return (
        <div className="logv">
            <div className="logv__bar">
                <div className="seg" role="radiogroup">
                    {levels.map(([value, label]) => (
                        <button
                            key={value}
                            role="radio"
                            aria-checked={level === value}
                            className={'seg__opt' + (level === value ? ' seg__opt--on' : '')}
                            onClick={() => setLevel(value)}
                        >
                            {label}
                        </button>
                    ))}
                </div>
                <select className="input vpick__select" value={tag} onChange={(e) => setTag(e.target.value)}>
                    <option value="">{t('console.allTags')}</option>
                    {tags.map((g) => (
                        <option key={g} value={g}>
                            [{g}]
                        </option>
                    ))}
                </select>
                <input
                    className="input logv__search"
                    value={query}
                    onChange={(e) => setQuery(e.target.value)}
                    placeholder={t('console.search')}
                    aria-label={t('console.search')}
                    spellCheck={false}
                />
                <button className="btn btn-ghost" onClick={copy} disabled={shown.length === 0}>
                    {copied ? t('console.copied') : t('console.copy')}
                </button>
            </div>
            <div className="logv__box" ref={box} onScroll={onScroll} style={{ height }}>
                {lines.length === 0 || shown.length === 0 ? (
                    <div className="logv__empty">{lines.length === 0 ? empty : t('console.noMatch')}</div>
                ) : (
                    <div style={{ height: shown.length * ROW, position: 'relative' }}>
                        {shown.slice(first, last).map((i, k) => (
                            <div
                                key={i}
                                className={'logv__line logv__line--' + infos[i].level}
                                style={{ top: (first + k) * ROW }}
                            >
                                {lines[i]}
                            </div>
                        ))}
                    </div>
                )}
            </div>
            <div className="logv__foot">
                <span>
                    {t('console.lines', { shown: shown.length, total: lines.length })}
                    {dropped > 0 && ` · ${t('console.trimmed', { max: lines.length })}`}
                </span>
                {follow && !atEnd && shown.length > 0 && (
                    <button className="err__more logv__resume" onClick={toEnd}>
                        {t('console.paused')} · {t('console.resume')}
                    </button>
                )}
            </div>
        </div>
    )
}
