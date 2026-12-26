/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

/** The texts of the window around the pages (sidebar, self-update), in the three languages. */
const pt_BR = {
    'app.nav.settings': 'Ajustes',
    'app.nav.console': 'Console',
    'app.accounts': 'Contas',
    'app.offline': 'Offline',
    'app.microsoft': 'Microsoft',
    'app.updating': 'Atualizando o Stein Client para a versão {version}…',
    'app.diagnostic': 'Diagnóstico ativo',
    'app.diagnosticHint': 'O jogo grava um perfil do Java (JFR) enquanto roda. Desligue em Ajustes.',
    'app.benchRunning': 'Benchmark em andamento',
}
type Keys = keyof typeof pt_BR
const en_US: Record<Keys, string> = {
    'app.nav.settings': 'Settings',
    'app.nav.console': 'Console',
    'app.accounts': 'Accounts',
    'app.offline': 'Offline',
    'app.microsoft': 'Microsoft',
    'app.updating': 'Updating the Stein Client to version {version}…',
    'app.diagnostic': 'Diagnostics on',
    'app.diagnosticHint': 'The game records a Java profile (JFR) while it runs. Turn it off in Settings.',
    'app.benchRunning': 'Benchmark running',
}
const es_ES: Record<Keys, string> = {
    'app.nav.settings': 'Ajustes',
    'app.nav.console': 'Consola',
    'app.accounts': 'Cuentas',
    'app.offline': 'Offline',
    'app.microsoft': 'Microsoft',
    'app.updating': 'Actualizando el Stein Client a la versión {version}…',
    'app.diagnostic': 'Diagnóstico activo',
    'app.diagnosticHint': 'El juego graba un perfil de Java (JFR) mientras funciona. Desactívalo en Ajustes.',
    'app.benchRunning': 'Benchmark en curso',
}
export const app = { pt_BR, en_US, es_ES }
