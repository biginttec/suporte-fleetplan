#!/bin/bash
# Instala o Fleetplan Atendimento só para o usuário atual, sem sudo.
# Convive com o RustDesk comum. Para remover: ./instalar.sh --remover
set -euo pipefail
AQUI="$(cd "$(dirname "$0")" && pwd)"
DADOS="${XDG_DATA_HOME:-$HOME/.local/share}"
DESTINO="$DADOS/fleetplan-atendimento/programa"
ATALHO="$DADOS/applications/fleetplan-atendimento.desktop"
ICONE="$DADOS/icons/hicolor/256x256/apps/fleetplan-atendimento.png"
if [ "${1:-}" = "--remover" ]; then
  rm -rf "$DESTINO"; rm -f "$ATALHO" "$ICONE"
  echo "Removido. As configurações ficaram guardadas."; exit 0
fi
test -x "$AQUI/programa/fleetplan-atendimento"
mkdir -p "$(dirname "$DESTINO")" "$(dirname "$ATALHO")" "$(dirname "$ICONE")"
rm -rf "$DESTINO.novo"; cp -r "$AQUI/programa" "$DESTINO.novo"
rm -rf "$DESTINO"; mv "$DESTINO.novo" "$DESTINO"
cp "$AQUI/icone.png" "$ICONE"
cat > "$ATALHO" <<FIM
[Desktop Entry]
Type=Application
Name=Fleetplan Atendimento
Comment=Conectar ao computador do cliente
Exec="$DESTINO/fleetplan-atendimento"
Icon=fleetplan-atendimento
Terminal=false
Categories=Network;RemoteAccess;
StartupWMClass=fleetplan-atendimento
FIM
update-desktop-database "$DADOS/applications" 2>/dev/null || true
gtk-update-icon-cache -q -t "$DADOS/icons/hicolor" 2>/dev/null || true
echo "Instalado. Procure por \"Fleetplan Atendimento\" no menu."
