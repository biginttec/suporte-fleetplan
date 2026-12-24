# Suporte Fleetplan

Versão modificada do [RustDesk](https://github.com/rustdesk/rustdesk) 1.5.5, feita pela Fleetplan
em dezembro de 2026 para o atendimento remoto aos seus clientes. Não é um produto do RustDesk nem
tem o apoio dele. Licença: AGPL-3.0, a mesma do original (`LICENCE`). Este repositório é o código
completo da versão distribuída.

## O que muda

- `src/fleetplan.rs`: servidor e chave pública embutidos; só recebe conexão; não instala; senha
  só temporária; configurações de rede escondidas. Aplicado em `load_custom_client`
  (`src/common.rs`). Com outro nome, a atualização automática do RustDesk fica desligada.
- Nome e ícones (`res/`, `flutter/assets/`, `flutter/windows/`, `libs/portable/Cargo.toml`).
- `.github/workflows/suporte-fleetplan.yml`: compila só para Windows de 64 bits, a cada push ou à mão. As outras
  rotinas do projeto foram retiradas desta branch.

- Edição **Fleetplan Atendimento** (feature `atendimento`), para a equipe da Fleetplan: só conecta,
  com nome, configuração e ícone próprios. Linux de 64 bits, `.github/workflows/fleetplan-atendimento-linux.yml`.

- Edição **Fleetplan Técnico** (feature `tecnico`), para os técnicos do suporte: atende clientes e
  também recebe conexão, com o ID e a senha temporária, sem código de atendimento. Windows de 64
  bits, na mesma rotina do Suporte Fleetplan (`Fleetplan-Tecnico-windows`).

- **Fleetplan Atendimento para Android** (feature `atendimento`, `flutter/android/`): só conecta, sem os
  serviços e permissões de ver ou controlar a tela do aparelho. `.github/workflows/fleetplan-atendimento-android.yml`.
  A chave de assinatura fica fora do repositório.

## Compilar

Actions › Suporte Fleetplan (Windows) › Run workflow, na branch `fleetplan`. O programa sai em
Artifacts. Ainda sem assinatura digital.

Nunca colocar aqui senha, certificado ou a chave secreta do servidor.

## Código de atendimento

A edição do cliente abre travada: mostra o ID e a senha, e aceita conexão, só depois que o
usuário digita o código da tela de Suporte do FleetPlan. O código vale 15 minutos e um uso;
quem confere é o FleetPlan (`POST /api/suporte/liberar`). A liberação fica na memória do
programa: fechou, pede outro código. A trava está em `src/fleetplan.rs` (`bloqueado`) e em
`src/server/connection.rs` (`on_open`); a tela, em `flutter/lib/fleetplan.dart`.

O push gera a versão de **teste**, que fala com o ambiente de desenvolvimento. A dos clientes
sai em Actions › Suporte Fleetplan (Windows) › Run workflow, escolhendo `producao`.
