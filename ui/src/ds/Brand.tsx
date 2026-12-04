/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

import sc from '../assets/sc.png'
import scSmall from '../assets/sc-small.png'
import stein from '../assets/stein.png'

/** The "Stein" wordmark (blackletter, wider than tall). Height is fixed; width follows the aspect ratio. */
export function Logo({ height, className = '' }: { height: number; className?: string }) {
    return <img className={'brand-logo ' + className} src={stein} height={height} alt="Stein" draggable={false} />
}

/** The SC monogram, the Stein Client's own icon (the app icon). Small sizes use a version with a thicker ring. */
export function Monogram({ size }: { size: number }) {
    return <img className="brand-sc" src={size <= 24 ? scSmall : sc} width={size} height={size} alt="" draggable={false} />
}
