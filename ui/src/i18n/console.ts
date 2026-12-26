/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

/** The texts of the Console page and its log view, in the three languages. */
const pt_BR = {
    'console.title': 'Console',
    'console.lead': 'O log do jogo em tempo real.',
    'console.current': 'Sessão atual',
    'console.session': 'Sessão',
    'console.levelAll': 'Tudo',
    'console.levelWarn': 'Avisos e erros',
    'console.levelError': 'Erros',
    'console.allTags': 'Todas as tags',
    'console.search': 'Pesquisar no log',
    'console.copy': 'Copiar',
    'console.copied': 'Copiado',
    'console.openFolder': 'Abrir pasta',
    'console.paused': 'Rolagem pausada',
    'console.resume': 'Ir para o fim',
    'console.empty': 'Nenhum log ainda. Ele aparece aqui quando o jogo abre.',
    'console.noMatch': 'Nenhuma linha com esses filtros.',
    'console.lines': '{shown} de {total} linhas',
    'console.trimmed': 'mostrando as últimas {max}',
    'console.loading': 'Carregando…',
}
type Keys = keyof typeof pt_BR
const en_US: Record<Keys, string> = {
    'console.title': 'Console',
    'console.lead': 'The game’s log, live.',
    'console.current': 'Current session',
    'console.session': 'Session',
    'console.levelAll': 'All',
    'console.levelWarn': 'Warnings and errors',
    'console.levelError': 'Errors',
    'console.allTags': 'All tags',
    'console.search': 'Search the log',
    'console.copy': 'Copy',
    'console.copied': 'Copied',
    'console.openFolder': 'Open folder',
    'console.paused': 'Scrolling paused',
    'console.resume': 'Jump to the end',
    'console.empty': 'No log yet. It shows up here when the game opens.',
    'console.noMatch': 'No line matches these filters.',
    'console.lines': '{shown} of {total} lines',
    'console.trimmed': 'showing the last {max}',
    'console.loading': 'Loading…',
}
const es_ES: Record<Keys, string> = {
    'console.title': 'Consola',
    'console.lead': 'El registro del juego en tiempo real.',
    'console.current': 'Sesión actual',
    'console.session': 'Sesión',
    'console.levelAll': 'Todo',
    'console.levelWarn': 'Avisos y errores',
    'console.levelError': 'Errores',
    'console.allTags': 'Todas las etiquetas',
    'console.search': 'Buscar en el registro',
    'console.copy': 'Copiar',
    'console.copied': 'Copiado',
    'console.openFolder': 'Abrir carpeta',
    'console.paused': 'Desplazamiento en pausa',
    'console.resume': 'Ir al final',
    'console.empty': 'Aún no hay registro. Aparece aquí cuando el juego abre.',
    'console.noMatch': 'Ninguna línea con esos filtros.',
    'console.lines': '{shown} de {total} líneas',
    'console.trimmed': 'mostrando las últimas {max}',
    'console.loading': 'Cargando…',
}
export const consoleTexts = { pt_BR, en_US, es_ES }
