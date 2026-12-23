//! Suporte Fleetplan: personalização embutida no programa.
//!
//! Duas edições: a do cliente (padrão), que só recebe conexão, e a de quem atende
//! (feature `atendimento`), que só conecta.
//!
//! Usa os mesmos mapas que o `custom.txt` do gerador oficial preenche (ver
//! `common::read_custom_client`), só que com valores fixos no código. Como o nome
//! deixa de ser "RustDesk", `is_custom_client()` já desliga a atualização automática
//! pelo RustDesk oficial.

use hbb_common::config;

/// Sem espaço: o RustDesk usa o nome em caminhos e comandos (validate_install_app_name).
#[cfg(not(feature = "atendimento"))]
const NOME: &str = "Suporte-Fleetplan";
#[cfg(feature = "atendimento")]
const NOME: &str = "Fleetplan-Atendimento";
const SERVIDOR: &str = "suporte.fleetplan.com.br";
/// Chave PÚBLICA do servidor (id_ed25519.pub). A secreta fica só na máquina.
const CHAVE: &str = "2GXVsXVEKMICKEPQC6vliVNVxZ7rCl9dplLT+mknCVM=";

#[cfg(not(feature = "atendimento"))]
const SENTIDO: &str = "incoming";
#[cfg(feature = "atendimento")]
const SENTIDO: &str = "outgoing";

/// Um sentido só, não instala, sem conta e sem agenda.
const FIXAS: &[(&str, &str)] = &[
    ("conn-type", SENTIDO),
    ("disable-installation", "Y"),
    ("disable-account", "Y"),
    ("disable-ab", "Y"),
];

/// Ninguém altera pela tela. Senha só temporária: o acesso depende de ele informar na hora.
const TRAVADAS: &[(&str, &str)] = &[
    ("custom-rendezvous-server", SERVIDOR),
    ("key", CHAVE),
    ("relay-server", ""),
    ("api-server", ""),
    ("verification-method", "use-temporary-password"),
    ("allow-remote-config-modification", "N"),
    ("enable-lan-discovery", "N"),
    ("direct-server", "N"),
];

const EMBUTIDAS: &[(&str, &str)] = &[
    ("hide-server-settings", "Y"),
    ("hide-proxy-settings", "Y"),
    ("hide-network-settings", "Y"),
    ("disable-change-permanent-password", "Y"),
    ("disable-change-id", "Y"),
];

pub fn aplicar() {
    *config::APP_NAME.write().unwrap() = NOME.to_owned();
    for (mapa, valores) in [
        (&*config::HARD_SETTINGS, FIXAS),
        (&*config::OVERWRITE_SETTINGS, TRAVADAS),
        (&*config::BUILTIN_SETTINGS, EMBUTIDAS),
    ] {
        let mut mapa = mapa.write().unwrap();
        for (k, v) in valores {
            mapa.insert(k.to_string(), v.to_string());
        }
    }
}
