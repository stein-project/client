/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

/** The texts of the Accounts page, in the three languages. */
const pt_BR = {
    'accounts.title': 'Contas',
    'accounts.lead': 'A conta em uso é a que entra no jogo.',
    'accounts.offlineTag': 'Offline',
    'accounts.inUse': 'Em uso',
    'accounts.offlineAccount': 'Conta offline',
    'accounts.microsoftAccount': 'Conta Microsoft',
    'accounts.use': 'Usar',
    'accounts.remove': 'Remover',
    'accounts.addMicrosoft': 'Adicionar conta Microsoft',
    'accounts.addOffline': 'Adicionar conta offline',
    'accounts.offlineNote':
        'Contas offline servem para jogar sozinho e em servidores sem autenticação. Precisam de uma conta original no launcher.',
    'accounts.nick': 'Nick',
    'accounts.nickLabel': 'Nick da conta offline',
    'accounts.add': 'Adicionar',
}
type Keys = keyof typeof pt_BR
const en_US: Record<Keys, string> = {
    'accounts.title': 'Accounts',
    'accounts.lead': 'The account in use is the one that joins the game.',
    'accounts.offlineTag': 'Offline',
    'accounts.inUse': 'In use',
    'accounts.offlineAccount': 'Offline account',
    'accounts.microsoftAccount': 'Microsoft account',
    'accounts.use': 'Use',
    'accounts.remove': 'Remove',
    'accounts.addMicrosoft': 'Add Microsoft account',
    'accounts.addOffline': 'Add offline account',
    'accounts.offlineNote':
        'Offline accounts are for playing alone and on servers without authentication. They need an original account in the launcher.',
    'accounts.nick': 'Nickname',
    'accounts.nickLabel': 'Offline account nickname',
    'accounts.add': 'Add',
}
const es_ES: Record<Keys, string> = {
    'accounts.title': 'Cuentas',
    'accounts.lead': 'La cuenta en uso es la que entra al juego.',
    'accounts.offlineTag': 'Offline',
    'accounts.inUse': 'En uso',
    'accounts.offlineAccount': 'Cuenta offline',
    'accounts.microsoftAccount': 'Cuenta Microsoft',
    'accounts.use': 'Usar',
    'accounts.remove': 'Quitar',
    'accounts.addMicrosoft': 'Añadir cuenta Microsoft',
    'accounts.addOffline': 'Añadir cuenta offline',
    'accounts.offlineNote':
        'Las cuentas offline sirven para jugar solo y en servidores sin autenticación. Necesitan una cuenta original en el launcher.',
    'accounts.nick': 'Nick',
    'accounts.nickLabel': 'Nick de la cuenta offline',
    'accounts.add': 'Añadir',
}
export const accounts = { pt_BR, en_US, es_ES }
