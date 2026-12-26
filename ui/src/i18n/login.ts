/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

/** The texts of the sign-in screen, in the three languages. */
const pt_BR = {
    'login.wait': 'Aguarde…',
    'login.signIn': 'Entrar com a Microsoft',
    'login.enterCode': 'Acesse microsoft.com/link e informe o código abaixo:',
    'login.copyAndOpen': 'Copiar e abrir',
    'login.partnerNote':
        'A Microsoft pedirá autorização para um aplicativo parceiro de login, o mesmo usado por launchers independentes. O Stein Client não tem acesso à sua senha.',
}
type Keys = keyof typeof pt_BR
const en_US: Record<Keys, string> = {
    'login.wait': 'Please wait…',
    'login.signIn': 'Sign in with Microsoft',
    'login.enterCode': 'Go to microsoft.com/link and enter the code below:',
    'login.copyAndOpen': 'Copy and open',
    'login.partnerNote':
        'Microsoft will ask you to authorize a partner sign-in app, the same one independent launchers use. The Stein Client never sees your password.',
}
const es_ES: Record<Keys, string> = {
    'login.wait': 'Espera…',
    'login.signIn': 'Iniciar sesión con Microsoft',
    'login.enterCode': 'Entra en microsoft.com/link e introduce el código de abajo:',
    'login.copyAndOpen': 'Copiar y abrir',
    'login.partnerNote':
        'Microsoft pedirá autorización para una aplicación asociada de inicio de sesión, la misma que usan los launchers independientes. El Stein Client no tiene acceso a tu contraseña.',
}
export const login = { pt_BR, en_US, es_ES }
