//! Marca de PC Partners sobre RustDesk.
//!
//! Todo lo que distingue a esta version (nombre y servidor) vive aqui. Para apuntar a otro
//! servidor basta cambiar `SERVIDOR_ID` y `CLAVE_PUBLICA` y volver a compilar.

use base::config::keys;
use hbb_common::config;

/// Solo letras, numeros, guiones y guion bajo: con este nombre se crean la carpeta de
/// instalacion, el servicio de Windows y el protocolo de enlaces.
pub const NOMBRE_APP: &str = "PCPartners-Soporte";

/// Servidor de pruebas en la red local. Cambiar por el dominio del servidor definitivo.
const SERVIDOR_ID: &str = "192.168.20.90";

/// Contenido de `id_ed25519.pub` del servidor. Es la clave publica: no es un secreto.
const CLAVE_PUBLICA: &str = "uHhwxyNzF05yNn8cZjSgr3qkJevAck9gqog1vsY1dVo=";

/// Se aplican como valores por omision: lo que el usuario guarde en Configuracion > Red gana.
pub fn aplicar() {
    *config::APP_NAME.write().unwrap() = NOMBRE_APP.to_owned();
    let mut ajustes = config::DEFAULT_SETTINGS.write().unwrap();
    ajustes.insert(
        keys::OPTION_CUSTOM_RENDEZVOUS_SERVER.to_owned(),
        SERVIDOR_ID.to_owned(),
    );
    ajustes.insert(
        keys::OPTION_KEY.to_owned(),
        CLAVE_PUBLICA.to_owned(),
    );
}
