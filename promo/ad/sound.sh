#!/usr/bin/env bash
# Makes the sound of the vertical ad: promo/ad/sound.sh <file.wav>. Called by render.sh.
# Everything is from Mixkit, under its Stock Music and Sound Effects Free Licenses (https://mixkit.co/license/): free in videos on social
# media and in ads, no credit needed. The files themselves must not be shared, so they are downloaded here and are not in the repository.
#   Music: "G Eazy Type" by Arulo, 80 beats a minute, a bar is 3 seconds.
set -euo pipefail
cd "$(dirname "$0")"
out=$1 from=https://assets.mixkit.co
mkdir -p sound
get() { [ -s "sound/$1" ] || curl -sSf -m 60 -A Mozilla/5.0 -o "sound/$1" "$from/$2"; }
get music.mp3 music/447/447.mp3
get click.wav active_storage/sfx/1113/1113.wav   # Mouse click close
get wind.wav active_storage/sfx/1461/1461.wav    # Short wind swoosh
get pass.wav active_storage/sfx/1469/1469.wav    # Flying fast swoosh
get rise.wav active_storage/sfx/1490/1490.wav    # Fast whoosh transition
get drum.wav active_storage/sfx/563/563.wav      # Drum deep impact
get bass.wav active_storage/sfx/2299/2299.wav    # Short bass hit

graph= mix= count=0
add() { graph+="$1[a$count];" mix+="[a$count]" count=$((count + 1)); }
# music <second of the ad> <from> <to> [filters]: a part of the track. All parts begin on a beat.
music() {
  local long; long=$(awk "BEGIN { print $3 - $2 }")
  add "[0:a]atrim=$2:$3,asetpts=PTS-STARTPTS,${4:+$4,}afade=t=in:d=0.004,afade=t=out:st=$(awk "BEGIN { print $long - 0.012 }"):d=0.012,adelay=$(ms "$1"):all=1"
}
# hit <second of the ad> <input> <second of its accent> <volume>
hit() { add "[$2:a]volume=$4,adelay=$(ms "$(awk "BEGIN { print $1 - $3 }")"):all=1"; }
ms() { awk "BEGIN { printf \"%d\", $1 * 1000 + 0.5 }"; }

music 0 0 5.25 volume=3dB
music 5.25 5.25 12 'lowpass=f=480,lowpass=f=480,volume=3dB'   # behind a wall while the settings load
music 12 21.75 24 volume=3dB
music 14.25 24 36
music 26.25 36 39.75 volume=1.5dB
music 30 39.75 40.5 volume=-7dB     # room for the rise before a big number
music 30.75 52.5 55.5
music 33.75 55.5 56.25 volume=-8dB
music 34.5 56.25 60
music 38.25 46.5 48
music 39.75 90 93.75 'afade=t=out:st=2.9:d=0.85'
for t in 6.05 7 9.03; do hit $t 1 0.01 0.5; done              # CLICKS of ad.html
for t in 20.25 22.683 26.967; do hit $t 1 0.01 0.55; done     # the clicks that examples/film.rs prints, from UI_FROM
hit 9.95 2 0.163 0.3
hit 12 6 0.06 0.5
hit 14.25 5 0.16 0.35
hit 19.25 3 0.51 0.3
for t in 30.75 34.5; do hit $t 4 0.75 1.2; hit $t 5 0.16 0.75; done
hit 39.75 5 0.16 0.6

inputs=(); for f in music.mp3 click.wav wind.wav pass.wav rise.wav drum.wav bass.wav; do inputs+=(-i "sound/$f"); done
graph+="${mix}amix=inputs=$count:normalize=0:duration=longest,aformat=sample_rates=48000:channel_layouts=stereo,apad,atrim=0:43.5"
loud() { ffmpeg -hide_banner -i "$1" -af ebur128 -f null - 2>&1 | awk '/I:/ { v = $2 } END { print v }'; }
ffmpeg -v error -y "${inputs[@]}" -filter_complex "$graph" -c:a pcm_f32le sound/mix.wav
gain=$(awk "BEGIN { print -13.6 - ($(loud sound/mix.wav)) }")
ffmpeg -v error -y -i sound/mix.wav -af "volume=${gain}dB,aresample=192000,alimiter=limit=0.82:attack=2:release=60:level=0,aresample=48000" -c:a pcm_s24le "$OLDPWD/$out"
