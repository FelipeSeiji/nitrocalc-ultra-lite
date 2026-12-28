#!/bin/sh
set -eu
cd "$(dirname "$0")"
mkdir -p "$HOME/.local/bin" "$HOME/.local/share/applications" "$HOME/.config/nitro-ultra"
install -m755 nitro-ultra "$HOME/.local/bin/nitro-ultra"
for f in theme.css keys.conf; do
 src="$HOME/.config/nitrocalc/$f"
 test -f "$src" || src="$f"
 test -f "$HOME/.config/nitro-ultra/$f" || cp "$src" "$HOME/.config/nitro-ultra/"
done
cat >"$HOME/.local/share/applications/nitro-ultra.desktop" <<END
[Desktop Entry]
Type=Application
Name=NitroCalc Ultra Lite
GenericName=Calculadora científica
Exec="$HOME/.local/bin/nitro-ultra"
Icon=accessories-calculator
Categories=Utility;Calculator;
Terminal=false
END
if [ -x nitrocalc-bases ]; then
  install -m755 nitrocalc-bases "$HOME/.local/bin/"
fi
