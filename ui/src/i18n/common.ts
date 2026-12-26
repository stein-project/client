/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

/** The texts shared by several screens (buttons, the window frame, error details), in the three languages. */
const pt_BR = {
    'common.back': 'Voltar',
    'common.cancel': 'Cancelar',
    'common.details': 'Detalhes',
    'common.hideDetails': 'Ocultar detalhes',
    'common.portable': 'portátil',
    'common.minimize': 'Minimizar',
    'common.maximize': 'Maximizar',
    'common.restore': 'Restaurar',
    'common.close': 'Fechar',
    'common.closeNotice': 'Fechar aviso',
}
type Keys = keyof typeof pt_BR
const en_US: Record<Keys, string> = {
    'common.back': 'Back',
    'common.cancel': 'Cancel',
    'common.details': 'Details',
    'common.hideDetails': 'Hide details',
    'common.portable': 'portable',
    'common.minimize': 'Minimize',
    'common.maximize': 'Maximize',
    'common.restore': 'Restore',
    'common.close': 'Close',
    'common.closeNotice': 'Close notice',
}
const es_ES: Record<Keys, string> = {
    'common.back': 'Volver',
    'common.cancel': 'Cancelar',
    'common.details': 'Detalles',
    'common.hideDetails': 'Ocultar detalles',
    'common.portable': 'portátil',
    'common.minimize': 'Minimizar',
    'common.maximize': 'Maximizar',
    'common.restore': 'Restaurar',
    'common.close': 'Cerrar',
    'common.closeNotice': 'Cerrar aviso',
}
export const common = { pt_BR, en_US, es_ES }
