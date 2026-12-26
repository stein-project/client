/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Copyright (c) 2026 Breno Xavier
 */

//! The error message the player reads. The full error (the anyhow chain, with paths and URLs) goes on the second
//! line, which the UI shows under "Details", and to the log; the first line says what happened and what to do, in the
//! launcher's language ([`crate::lang`]).

use crate::lang::pick;
use stein_client_auth::AuthError;

/// "Message for the player\ntechnical detail".
pub fn message(e: &anyhow::Error) -> String {
    format!("{}\n{e:#}", headline(e))
}

fn headline(e: &anyhow::Error) -> &'static str {
    for cause in e.chain() {
        if let Some(r) = cause.downcast_ref::<reqwest::Error>() {
            if r.is_timeout() || r.is_connect() || r.is_request() || r.is_body() || r.is_decode() {
                return pick(
                    "Sem conexão com os servidores de download. Verifique sua internet e tente novamente.",
                    "No connection to the download servers. Check your internet and try again.",
                    "Sin conexión con los servidores de descarga. Revisa tu internet e inténtalo de nuevo.",
                );
            }
            if r.is_status() {
                return pick(
                    "Um servidor de download não respondeu como esperado. Tente novamente em alguns minutos.",
                    "A download server did not answer as expected. Try again in a few minutes.",
                    "Un servidor de descarga no respondió como se esperaba. Inténtalo de nuevo en unos minutos.",
                );
            }
        }
        if let Some(io) = cause.downcast_ref::<std::io::Error>() {
            use std::io::ErrorKind::*;
            match io.kind() {
                PermissionDenied => {
                    return pick(
                        "Sem permissão para gravar os arquivos do jogo. Feche o Minecraft, se estiver aberto, e tente novamente.",
                        "No permission to write the game files. Close Minecraft if it is open and try again.",
                        "Sin permiso para escribir los archivos del juego. Cierra Minecraft si está abierto e inténtalo de nuevo.",
                    );
                }
                StorageFull => {
                    return pick(
                        "Não há espaço livre suficiente no disco.",
                        "There is not enough free disk space.",
                        "No hay suficiente espacio libre en el disco.",
                    )
                }
                _ => {}
            }
            // 32: ERROR_SHARING_VIOLATION (the file is open in another program, antivirus included).
            if io.raw_os_error() == Some(32) {
                return pick(
                    "Um arquivo do jogo está em uso por outro programa. Feche o Minecraft, se estiver aberto, e tente novamente.",
                    "A game file is in use by another program. Close Minecraft if it is open and try again.",
                    "Otro programa está usando un archivo del juego. Cierra Minecraft si está abierto e inténtalo de nuevo.",
                );
            }
        }
    }
    pick(
        "Não foi possível preparar o jogo. Tente novamente; se o problema continuar, gere um relatório (Ajustes › Gerar relatório).",
        "Could not get the game ready. Try again; if it keeps happening, generate a report (Settings › Generate report).",
        "No se pudo preparar el juego. Inténtalo de nuevo; si sigue pasando, genera un informe (Ajustes › Generar informe).",
    )
}

/// Same as [`message`], also writing the full error to the launcher's log ([`crate::launcherlog`]) for whoever helps.
/// `file` names another append-only file under `logs/stein-client` (the installer's); "launcher.log" is the launcher's
/// session log.
pub fn logged(root: &crate::paths::Root, file: &str, e: &anyhow::Error) -> String {
    if file == "launcher.log" {
        crate::launcherlog::error(root, &format!("{e:?}"));
    } else {
        crate::registry::note(root, file, &format!("{e:?}"));
    }
    message(e)
}

/// The message of a sign-in error in the launcher's language. The account crate's own texts are Portuguese (its
/// `Display`), kept for the command line.
pub fn auth(e: &AuthError) -> String {
    match e {
        AuthError::Http(_) => pick(
            "Sem conexão com a Microsoft. Verifique sua internet e tente novamente.",
            "No connection to Microsoft. Check your internet and try again.",
            "Sin conexión con Microsoft. Revisa tu internet e inténtalo de nuevo.",
        )
        .into(),
        AuthError::Json(_) => pick(
            "A Microsoft respondeu de forma inesperada. Tente novamente em instantes.",
            "Microsoft answered unexpectedly. Try again in a moment.",
            "Microsoft respondió de forma inesperada. Inténtalo de nuevo en un momento.",
        )
        .into(),
        AuthError::Expired => pick(
            "O código expirou. Clique em Entrar com a Microsoft para gerar outro.",
            "The code expired. Click Sign in with Microsoft to get another one.",
            "El código caducó. Haz clic en Entrar con Microsoft para generar otro.",
        )
        .into(),
        AuthError::Cancelled => pick("Entrada cancelada.", "Sign-in cancelled.", "Inicio de sesión cancelado.").into(),
        AuthError::Declined(why) => format!(
            "{} ({why}).",
            pick("A Microsoft recusou a entrada", "Microsoft declined the sign-in", "Microsoft rechazó el inicio de sesión")
        ),
        AuthError::NoXbox => pick(
            "Esta conta Microsoft ainda não tem um perfil Xbox. Acesse minecraft.net uma vez para criá-lo e tente novamente.",
            "This Microsoft account has no Xbox profile yet. Visit minecraft.net once to create it and try again.",
            "Esta cuenta Microsoft aún no tiene un perfil de Xbox. Entra una vez en minecraft.net para crearlo e inténtalo de nuevo.",
        )
        .into(),
        AuthError::NoMinecraft => pick(
            "Esta conta não possui o Minecraft: Java Edition.",
            "This account does not own Minecraft: Java Edition.",
            "Esta cuenta no tiene Minecraft: Java Edition.",
        )
        .into(),
        AuthError::NeedsLogin => pick(
            "A sessão desta conta expirou. Entre novamente.",
            "This account's session expired. Sign in again.",
            "La sesión de esta cuenta caducó. Vuelve a entrar.",
        )
        .into(),
        AuthError::Vault(why) => format!(
            "{} ({why}).",
            pick(
                "Não foi possível acessar o cofre de credenciais do Windows",
                "Could not open the Windows credential vault",
                "No se pudo acceder al almacén de credenciales de Windows",
            )
        ),
        AuthError::Unexpected { endpoint, detail } => format!(
            "{} ({endpoint}: {detail}).",
            pick("Erro inesperado ao entrar", "Unexpected error while signing in", "Error inesperado al entrar")
        ),
        AuthError::InvalidName => pick(
            "O nick deve ter de 3 a 16 caracteres, usando apenas letras, números e sublinhado (_).",
            "The nickname must have 3 to 16 characters: letters, numbers and underscore (_) only.",
            "El nick debe tener de 3 a 16 caracteres, solo letras, números y guion bajo (_).",
        )
        .into(),
        AuthError::DuplicateName => pick(
            "Já existe uma conta com esse nick.",
            "There is already an account with this nickname.",
            "Ya existe una cuenta con ese nick.",
        )
        .into(),
        AuthError::OwnerRequired => pick(
            "Contas offline exigem uma conta Microsoft com o Minecraft: Java Edition no launcher. Adicione uma conta original para continuar.",
            "Offline accounts need a Microsoft account with Minecraft: Java Edition in the launcher. Add an original account to continue.",
            "Las cuentas offline requieren una cuenta Microsoft con Minecraft: Java Edition en el launcher. Añade una cuenta original para continuar.",
        )
        .into(),
        AuthError::OwnerExpired => pick(
            "A sessão da sua conta original expirou. Entre novamente com ela para continuar usando contas offline.",
            "Your original account's session expired. Sign in with it again to keep using offline accounts.",
            "La sesión de tu cuenta original caducó. Vuelve a entrar con ella para seguir usando cuentas offline.",
        )
        .into(),
        AuthError::OwnerUnconfirmed => pick(
            "Não foi possível confirmar sua conta original. Conecte-se à internet e tente novamente.",
            "Could not confirm your original account. Connect to the internet and try again.",
            "No se pudo confirmar tu cuenta original. Conéctate a internet e inténtalo de nuevo.",
        )
        .into(),
    }
}
