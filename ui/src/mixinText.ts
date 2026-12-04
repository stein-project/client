/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

import { MixinIssue, MixinIssueCode } from './api'

/** The languages of the mixin warnings. */
export type Lang = 'pt_BR' | 'en_US' | 'es_ES'

/**
 * The language the warnings are shown in: the launcher's interface is in Portuguese, so they follow it. The other
 * languages are here for when the interface gets them.
 */
export const LANG: Lang = 'pt_BR'

type Texts = {
    /** One line per finding: `{mixin}`, `{target}` and `{other}` are filled in. */
    issue: Record<MixinIssueCode, string>
    /** The card's explanation when every warning comes from mixins (none from the Loader version). */
    body: { one: string; many: string }
    /** Before the hint from the Bridge's table. */
    instead: string
}

const TEXTS: Record<Lang, Texts> = {
    pt_BR: {
        issue: {
            gfx: '{mixin} mexe em {target}, que o Stein GFX desenha por conta própria: a mudança não aparece.',
            body: '{mixin} mexe em {target}, cujo corpo a Stein Bridge refez: só o começo e o fim ainda são do jogo.',
            redirect: '{mixin} mexe em {target}, que o jogo só chama pela Stein Bridge.',
            redirectCall: '{mixin} mira uma chamada a {target} que a Stein Bridge desviou: não vai rodar.',
            lwjgl: '{mixin} mexe no OpenGL do jogo ({target}), que o Stein GFX não usa para desenhar.',
            steinClass: '{mixin} mira uma classe do próprio Stein ({target}): o Stein Loader recusa.',
            bothOverwrite: '{mixin} substitui {target}, que {other} também substitui: só um dos dois vale.',
            bothRedirect: '{mixin} desvia {target}, que {other} também desvia: os dois não funcionam juntos.',
            overwriteInjected: '{mixin} substitui {target}, em que {other} também mexe.',
            injectOverwritten: '{mixin} mexe em {target}, que {other} substitui.',
        },
        body: {
            one: 'Ele mexe em partes do jogo que o Stein refez ou que outro mod também muda, e pode não funcionar direito. Você pode jogar assim mesmo ou desligar em Mods.',
            many: 'Eles mexem em partes do jogo que o Stein refez ou que outro mod também muda, e podem não funcionar direito. Você pode jogar assim mesmo ou desligar em Mods.',
        },
        instead: 'Alternativa',
    },
    en_US: {
        issue: {
            gfx: '{mixin} changes {target}, which Stein GFX draws on its own: the change does not show.',
            body: '{mixin} changes {target}, whose body the Stein Bridge rewrote: only its start and end are still the game’s.',
            redirect: '{mixin} changes {target}, which the game only calls through the Stein Bridge.',
            redirectCall: '{mixin} aims at a call to {target} that the Stein Bridge redirected: it will not run.',
            lwjgl: '{mixin} changes the game’s OpenGL ({target}), which Stein GFX does not draw with.',
            steinClass: '{mixin} aims at one of Stein’s own classes ({target}): the Stein Loader refuses it.',
            bothOverwrite: '{mixin} replaces {target}, which {other} replaces too: only one of them applies.',
            bothRedirect: '{mixin} redirects {target}, which {other} redirects too: the two do not work together.',
            overwriteInjected: '{mixin} replaces {target}, which {other} also changes.',
            injectOverwritten: '{mixin} changes {target}, which {other} replaces.',
        },
        body: {
            one: 'It changes parts of the game that Stein rewrote or that another mod also changes, and may not work properly. You can play anyway or turn it off in Mods.',
            many: 'They change parts of the game that Stein rewrote or that another mod also changes, and may not work properly. You can play anyway or turn them off in Mods.',
        },
        instead: 'Instead',
    },
    es_ES: {
        issue: {
            gfx: '{mixin} cambia {target}, que Stein GFX dibuja por su cuenta: el cambio no se ve.',
            body: '{mixin} cambia {target}, cuyo cuerpo rehízo la Stein Bridge: solo el inicio y el final siguen siendo del juego.',
            redirect: '{mixin} cambia {target}, que el juego solo llama a través de la Stein Bridge.',
            redirectCall: '{mixin} apunta a una llamada a {target} que la Stein Bridge desvió: no se ejecutará.',
            lwjgl: '{mixin} cambia el OpenGL del juego ({target}), que Stein GFX no usa para dibujar.',
            steinClass: '{mixin} apunta a una clase del propio Stein ({target}): el Stein Loader lo rechaza.',
            bothOverwrite: '{mixin} reemplaza {target}, que {other} también reemplaza: solo vale uno de los dos.',
            bothRedirect: '{mixin} desvía {target}, que {other} también desvía: los dos no funcionan juntos.',
            overwriteInjected: '{mixin} reemplaza {target}, que {other} también cambia.',
            injectOverwritten: '{mixin} cambia {target}, que {other} reemplaza.',
        },
        body: {
            one: 'Cambia partes del juego que Stein rehízo o que otro mod también cambia, y puede no funcionar bien. Puedes jugar igualmente o desactivarlo en Mods.',
            many: 'Cambian partes del juego que Stein rehízo o que otro mod también cambia, y pueden no funcionar bien. Puedes jugar igualmente o desactivarlos en Mods.',
        },
        instead: 'En su lugar',
    },
}

/** The texts in the warnings' language. */
export function mixinTexts(lang: Lang = LANG): Texts {
    return TEXTS[lang]
}

/** One finding as a sentence. */
export function issueText(i: MixinIssue, lang: Lang = LANG): string {
    const template = TEXTS[lang].issue[i.code] ?? '{mixin}: {target}'
    return template.replace('{mixin}', i.mixin).replace('{target}', i.target).replace('{other}', i.other ?? '')
}
