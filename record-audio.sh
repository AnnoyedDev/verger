#!/bin/bash
cd "$(dirname "$0")"
mkdir -p recordings
pid=; cur=
stop() { [ -n "$pid" ] && { pkill -f -- "--monitor-stream=$cur " ; wait $pid; }; }
trap 'stop; echo; ls -l recordings | tail -5; exit' INT TERM

newest() {
  pactl -f json list sink-inputs | python3 -c '
import json, sys
s = [i for i in json.load(sys.stdin) if i["properties"].get("application.name") in ("AMPLibraryAgent", "AppleMusic") and not i["corked"]]
print(max((i["index"] for i in s), default=""))'
}

echo "Waiting for Apple Music audio (Ctrl+C to stop)..."
while :; do
  id=$(newest)
  if [ -n "$id" ] && [ "$id" != "$cur" ]; then
    stop
    cur=$id; f="recordings/$(date +%Y%m%d-%H%M%S)-stream$id.flac"
    echo "recording stream $id -> $f"
    setsid bash -c 'parec --monitor-stream="$1" --format=float32le --rate=48000 --channels=2 --raw 2>/dev/null |
      ffmpeg -nostdin -loglevel error -f f32le -ar 48000 -ac 2 -i - -c:a flac -sample_fmt s32 -bits_per_raw_sample 24 "$2"' _ "$id" "$f" &
    pid=$!
  fi
  sleep 1
done
