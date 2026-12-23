#!/usr/bin/env bash
set -euo pipefail

# Builds the genuine sinter-kit-blood ReBirth demo artifacts:
#   1. Checks & runs all Blood unit tests
#   2. Exports real procedural SVG rack panels via sinter_cli rebirth-panel
#   3. Compiles sinter_wasm (including Acid303, ClassicDrumMachine, Dx7ChordSynth, GlitchRack) to docs/sinter_engines.wasm

echo "==> Checking Blood workspace..."
blood load .
blood check

echo "==> Running Blood tests..."
blood test

echo "==> Exporting real Blood hardware SVGs..."
blood run sinter_cli.main -- rebirth-panel rebirth_silver docs/rebirth_silver.svg
blood run sinter_cli.main -- rebirth-panel studio_dark docs/rebirth_dark.svg

echo "==> Compiling sinter_wasm to docs/sinter_engines.wasm..."
blood build apps/sinter_wasm --target wasm32-unknown-unknown --emit cdylib -o docs/sinter_engines.wasm

echo "Done! Real Blood WASM & SVGs updated in docs/."
