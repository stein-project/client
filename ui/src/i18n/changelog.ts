/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

/** The texts of the "What's new" page, in the three languages. */
const pt_BR = {
    'changelog.title': 'Novidades',
    'changelog.lead': 'O que mudou em cada versão do Stein e dos mods.',
    'changelog.onSite': 'Ver no site',
    'changelog.loading': 'Carregando…',
    'changelog.offline': 'As novidades aparecem quando houver conexão.',
    'changelog.extras': 'Adições',
    'changelog.extrasNote': 'Extras do Stein e mods de outros autores.',
    'changelog.filter': 'Filtrar',
    'changelog.all': 'Todos',
    'changelog.inUse': 'Em uso',
}
type Keys = keyof typeof pt_BR
const en_US: Record<Keys, string> = {
    'changelog.title': 'What’s new',
    'changelog.lead': 'What changed in each version of Stein and the mods.',
    'changelog.onSite': 'View on the website',
    'changelog.loading': 'Loading…',
    'changelog.offline': 'The release notes show up once there is a connection.',
    'changelog.extras': 'Additions',
    'changelog.extrasNote': 'Stein extras and mods by other authors.',
    'changelog.filter': 'Filter',
    'changelog.all': 'All',
    'changelog.inUse': 'In use',
}
const es_ES: Record<Keys, string> = {
    'changelog.title': 'Novedades',
    'changelog.lead': 'Lo que cambió en cada versión de Stein y de los mods.',
    'changelog.onSite': 'Ver en el sitio',
    'changelog.loading': 'Cargando…',
    'changelog.offline': 'Las novedades aparecen cuando haya conexión.',
    'changelog.extras': 'Añadidos',
    'changelog.extrasNote': 'Extras de Stein y mods de otros autores.',
    'changelog.filter': 'Filtrar',
    'changelog.all': 'Todos',
    'changelog.inUse': 'En uso',
}
export const changelog = { pt_BR, en_US, es_ES }
