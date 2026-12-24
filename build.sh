#!/bin/sh
set -eu
cd "$(dirname "$0")"
rustc --edition=2021 -C opt-level=z -C lto -C codegen-units=1 -C panic=abort -C strip=symbols -C link-args="-Wl,-T,compact.ld,--no-eh-frame-hdr,--build-id=none,-z,noseparate-code,-l:libX11.so.6,-lm,-lc" main.rs -o nitro-ultra
strip --strip-section-headers nitro-ultra
