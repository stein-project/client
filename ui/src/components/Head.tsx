/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

import { CSSProperties, useEffect, useState } from 'react'

import { Account, accountSkin } from '../api'

/** A skin and its height: 64 (current skins) or 32 (the old format). Its width is always 64. */
type Skin = { url: string; height: number }

/** The skins already loaded, by uuid or name: the head does not blink when a page opens again. */
const loaded = new Map<string, Skin | null>()

/**
 * An account's avatar: the face of its skin with the hat layer over it, or the name's initial when there is none.
 * Offline accounts show the skin of whoever owns that nickname, if anyone does.
 */
export function Head({ account, size = 28 }: { account: Account; size?: number }) {
    const who = account.offline ? account.name : account.uuid
    const [skin, setSkin] = useState<Skin | null | undefined>(loaded.get(who))
    useEffect(() => {
        if (loaded.has(who)) {
            setSkin(loaded.get(who))
            return
        }
        let live = true
        const done = (s: Skin | null) => {
            loaded.set(who, s)
            if (live) setSkin(s)
        }
        accountSkin(who)
            .then((url) => {
                if (!url) return done(null)
                // Only the size is read, which needs no CORS; the head is cut out with CSS.
                const img = new Image()
                img.onload = () => done(img.naturalWidth === 64 ? { url, height: img.naturalHeight } : null)
                img.onerror = () => done(null)
                img.src = url
            })
            .catch(() => done(null))
        return () => {
            live = false
        }
    }, [who])
    return (
        <div className="who__head" style={{ width: size, height: size, position: 'relative' }}>
            {skin ? (
                <>
                    <span style={part(skin, 8, size)} />
                    <span style={part(skin, 40, size)} />
                </>
            ) : (
                account.name.slice(0, 1).toUpperCase()
            )}
        </div>
    )
}

/** The 8x8 square at (x, 8) of the skin, scaled to fill the head: x 8 is the face, x 40 the hat layer. */
function part(skin: Skin, x: number, size: number): CSSProperties {
    return {
        position: 'absolute',
        inset: 0,
        width: size,
        height: size,
        backgroundImage: `url("${skin.url}")`,
        backgroundRepeat: 'no-repeat',
        backgroundSize: `${size * 8}px ${(size * skin.height) / 8}px`,
        backgroundPosition: `${-(x * size) / 8}px ${-size}px`,
        imageRendering: 'pixelated',
    }
}
