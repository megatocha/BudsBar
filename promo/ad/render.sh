#!/usr/bin/env bash
# Makes the vertical ad: dist/promotion/video/ad.mp4, 1080x1920, sixty frames a second, with music.
#   promo/ad/render.sh          everything
#   promo/ad/render.sh parts    only the pictures that ad.html needs, to look at it in a browser: ad.html?play
# Needs ffmpeg, Node, Edge and Windows 11 24H2, whose icons it takes for the settings. The numbers of the comparison were measured by hand, see the notes in the page.
set -euo pipefail
cd "$(dirname "$0")/../.."
here=promo/ad frames=promo/ad/frames
rm -rf "$frames"
mkdir -p "$frames/ui" "$frames/all" dist/promotion/video
cargo build --release --example film
film=${CARGO_TARGET_DIR:-target}/x86_64-pc-windows-gnullvm/release/examples/film.exe
"$film" 2.4 square en ad 2>/dev/null | ffmpeg -v error -f rawvideo -pix_fmt bgra -s 950x1092 -r 60 -i - -pix_fmt rgb24 "$frames/ui/%04d.png" &
# The taskbar for the close look at the widget.
"$film" 9 square en ad 2>/dev/null | ffmpeg -v error -f rawvideo -pix_fmt bgra -s 3564x4096 -r 60 -i - -frames:v 1 -vf crop=3564:432:0:3664 "$frames/band.png" || true &
# The widget under the mouse, alone.
size=$("$film" 9 square en widget 2>&1 >/dev/null | sed -n 's/^widget //p' | tr -d '\r')
"$film" 9 square en widget 2>/dev/null | ffmpeg -v error -f rawvideo -pix_fmt bgra -s "$size" -i - -pix_fmt rgba "$frames/widget.png" &
node "$here/icons.mjs" "$frames/icons"
wait
[ "${1:-}" = parts ] && exit
"$here/sound.sh" "$frames/sound.wav" &
node "$here/shoot.mjs" "$here/ad.html" "$frames/all" all
wait $!
ffmpeg -v error -y -framerate 60 -i "$frames/all/%05d.png" -i "$frames/sound.wav" -vf "scale=out_color_matrix=bt709:out_range=tv" -c:v libx264 -preset medium \
    -tune animation -crf 14 -pix_fmt yuv420p -colorspace bt709 -color_primaries bt709 -color_trc bt709 -c:a aac -b:a 256k -movflags +faststart dist/promotion/video/ad.mp4
rm -rf "$frames"
