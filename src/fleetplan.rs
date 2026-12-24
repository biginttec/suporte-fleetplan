//! Suporte Fleetplan: personalização embutida no programa.
//!
//! Três edições: a do cliente (padrão), que só recebe conexão; a de quem atende
//! (feature `atendimento`), que só conecta; e a dos técnicos (feature `tecnico`), que
//! atende clientes e também recebe conexão, sem código de atendimento.
//!
//! Usa os mesmos mapas que o `custom.txt` do gerador oficial preenche (ver
//! `common::read_custom_client`), só que com valores fixos no código. Como o nome
//! deixa de ser "RustDesk", `is_custom_client()` já desliga a atualização automática
//! pelo RustDesk oficial.

use hbb_common::{config, log, tokio};

/// Sem espaço: o RustDesk usa o nome em caminhos e comandos (validate_install_app_name).
#[cfg(not(any(feature = "atendimento", feature = "tecnico")))]
const NOME: &str = "Suporte-Fleetplan";
#[cfg(feature = "atendimento")]
const NOME: &str = "Fleetplan-Atendimento";
#[cfg(feature = "tecnico")]
const NOME: &str = "Fleetplan-Tecnico";

#[cfg(all(feature = "atendimento", feature = "tecnico"))]
compile_error!("Escolha uma edição só: atendimento ou tecnico.");

const SERVIDOR: &str = "suporte.fleetplan.com.br";
/// Chave PÚBLICA do servidor (id_ed25519.pub). A secreta fica só na máquina.
const CHAVE: &str = "2GXVsXVEKMICKEPQC6vliVNVxZ7rCl9dplLT+mknCVM=";

#[cfg(not(any(feature = "atendimento", feature = "tecnico")))]
const SENTIDO: &str = "incoming";
#[cfg(feature = "atendimento")]
const SENTIDO: &str = "outgoing";
/// Qualquer outro valor vale para os dois sentidos (config::is_incoming_only/is_outgoing_only).
#[cfg(feature = "tecnico")]
const SENTIDO: &str = "both";

/// Sentido da edição, não instala, sem conta e sem agenda.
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
    // black_box: mantém o nome inteiro no binário, onde a compilação confere a edição.
    *config::APP_NAME.write().unwrap() = std::hint::black_box(NOME).to_owned();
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

// Código de atendimento: a edição do cliente abre travada e só aceita conexão depois
// que o usuário digita o código da tela de Suporte do FleetPlan. A liberação fica só na
// memória deste processo, que é quem recebe a conexão: fechou o programa, pede outro.

use std::sync::atomic::{AtomicBool, Ordering};

/// Endereço do FleetPlan. A compilação de teste troca pelo ambiente de desenvolvimento.
const API: &str = match option_env!("FLEETPLAN_API") {
    Some(endereco) => endereco,
    None => "https://app.fleetplan.com.br",
};

/// O que o atendente lê ao tentar conectar antes do código.
pub const AVISO_BLOQUEADO: &str =
    "O cliente ainda não digitou o código de atendimento no Suporte Fleetplan.";

static LIBERADO: AtomicBool = AtomicBool::new(false);

/// Só a edição do cliente pede código: a de quem atende não recebe conexão, e o técnico
/// passa o ID e a senha a um colega.
pub fn exige_codigo() -> bool {
    cfg!(not(any(feature = "atendimento", feature = "tecnico")))
}

pub fn bloqueado() -> bool {
    exige_codigo() && !LIBERADO.load(Ordering::SeqCst)
}

/// Confere o código no FleetPlan. Devolve "ok", "codigo", "tentativas" ou "conexao".
#[tokio::main(flavor = "current_thread")]
pub async fn liberar(codigo: String) -> &'static str {
    let corpo = serde_json::json!({
        "codigo": codigo,
        "id": config::Config::get_id(),
        "computador": crate::common::hostname(),
        "versao": crate::VERSION,
    })
    .to_string();
    let envio = crate::common::post_request_with_status(
        format!("{API}/api/suporte/liberar"),
        corpo,
        "",
    );
    let (status, resposta) = match hbb_common::timeout(20_000, envio).await {
        Ok(Ok(r)) => r,
        Ok(Err(erro)) => {
            log::error!("Código de atendimento: sem resposta do FleetPlan: {erro}");
            return "conexao";
        }
        Err(_) => {
            log::error!("Código de atendimento: o FleetPlan demorou a responder");
            return "conexao";
        }
    };
    let resultado = interpretar(status, &resposta);
    if resultado == "ok" {
        LIBERADO.store(true, Ordering::SeqCst);
    } else {
        log::warn!("Código de atendimento não liberado: HTTP {status}");
    }
    resultado
}

/// Só libera com HTTP 200 e `liberado: true`: uma página de login ou de erro no caminho não vale.
fn interpretar(status: u16, corpo: &str) -> &'static str {
    let liberado = serde_json::from_str::<serde_json::Value>(corpo)
        .ok()
        .and_then(|v| v.get("liberado").and_then(|l| l.as_bool()));
    match (status, liberado) {
        (200, Some(true)) => "ok",
        (422, Some(false)) => "codigo",
        (429, _) => "tentativas",
        _ => "conexao",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_libera_com_a_resposta_certa() {
        assert_eq!(interpretar(200, r#"{"liberado":true}"#), "ok");
        assert_eq!(interpretar(422, r#"{"liberado":false}"#), "codigo");
        assert_eq!(interpretar(429, r#"{"message":"x"}"#), "tentativas");
        assert_eq!(interpretar(200, "<html>login</html>"), "conexao");
        assert_eq!(interpretar(200, r#"{"liberado":false}"#), "conexao");
        assert_eq!(interpretar(302, ""), "conexao");
        assert_eq!(interpretar(500, r#"{"liberado":true}"#), "conexao");
    }
}
