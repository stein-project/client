/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

import stein from '../assets/stein.png'

/** The "Stein" wordmark (blackletter, wider than tall). Height is fixed; width follows the aspect ratio. */
export function Logo({ height, className = '' }: { height: number; className?: string }) {
    return <img className={'brand-logo ' + className} src={stein} height={height} alt="Stein" draggable={false} />
}

/** The S drawn at each size and screen scale, by file name ("42@150"). Made by tools/MakeIcons.java. */
const S = Object.fromEntries(
    Object.entries(import.meta.glob<string>('../assets/s/*.png', { eager: true, import: 'default' })).map(([path, url]) => [
        path.slice(path.lastIndexOf('/') + 1, -'.png'.length),
        url,
    ]),
)
const SCALES = [100, 125, 150, 175, 200, 300]

/** The Stein "S", the same shape as the app icon. One image per screen scale, so it is never resized. */
export function Monogram({ size }: { size: 16 | 42 }) {
    return (
        <img
            className="brand-s"
            src={S[`${size}@100`]}
            srcSet={SCALES.map((scale) => `${S[`${size}@${scale}`]} ${scale / 100}x`).join(', ')}
            width={size}
            height={size}
            alt=""
            draggable={false}
        />
    )
}
