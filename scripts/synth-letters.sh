#!/usr/bin/env bash
# Synthesizes the spoken letters of the sound cue with eSpeak NG
# (https://github.com/espeak-ng/espeak-ng). Its output is not covered by its
# licence, so the clips can ship with the game.
#
# usage: scripts/synth-letters.sh   (or `just letters`)
# Override the voice with VOICE=..., e.g. VOICE=en-us+m3.
set -euo pipefail

VOICE="${VOICE:-en-us+f3}"
SPEED="${SPEED:-130}" # words per minute
PITCH="${PITCH:-50}"  # 0-99
OUT="$(dirname "$0")/../assets/audio"

command -v espeak-ng >/dev/null || {
    echo "espeak-ng not found (macOS: brew install espeak-ng, Debian/Ubuntu: apt install espeak-ng)" >&2
    exit 1
}

mkdir -p "$OUT"
for letter in c h k l q r s t; do
    upper="$(echo "$letter" | tr '[:lower:]' '[:upper:]')"
    espeak-ng -v "$VOICE" -s "$SPEED" -p "$PITCH" -a 160 -w "$OUT/$letter.wav" "$upper"
    echo "$OUT/$letter.wav"
done
