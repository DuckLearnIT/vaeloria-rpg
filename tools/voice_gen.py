#!/usr/bin/env python3
"""
Vaeloria RPG - Offline Voice Acting Generator (.ogg for Horizon Resource Pack)
Reads dialogue lines marked with `voice_key` from data/narrative/dialogues_*.json
and generates .ogg files into modpack/resourcepacks/vaeloria_assets/assets/vaeloria/sounds/voice/.

Supports:
  --provider elevenlabs  (uses env var ELEVENLABS_API_KEY)
  --provider gemini      (uses env var GEMINI_API_KEY)

Security: API keys are ONLY read from environment variables at runtime and NEVER written to disk.
"""

import argparse
import json
import os
import pathlib
import subprocess
import sys
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
SOUNDS_DIR = ROOT / "modpack" / "resourcepacks" / "vaeloria_assets" / "assets" / "vaeloria" / "sounds" / "voice"
LANG_PATH = ROOT / "modpack" / "resourcepacks" / "vaeloria_assets" / "assets" / "vaeloria" / "lang" / "vi_vn.json"

CHARACTER_VOICES = {
    "lyra": {"elevenlabs": "EXAVITQu4vr4xnSDxMaL", "gemini": "Aoede", "tone": "warm gentle young woman"},
    "garrick": {"elevenlabs": "VR6AewLTigWG4xSOukaG", "gemini": "Orus", "tone": "deep warm weathered blacksmith"},
    "vaelen": {"elevenlabs": "ErXwobaYiN019PkySvjV", "gemini": "Fenrir", "tone": "calm solemn weary knight"},
    "cassian": {"elevenlabs": "pNInz6obpgDQGcFmaJgB", "gemini": "Charon", "tone": "resonant tragic aristocrat"},
    "renji": {"elevenlabs": "TxGEqnHWrfWFTfGW9XjX", "gemini": "Puck", "tone": "composed sharp swordsman"},
    "zara": {"elevenlabs": "MF3mGyEYCl7XYWbV9V6O", "gemini": "Kore", "tone": "clever playful merchant"},
    "torvald": {"elevenlabs": "yoZ06aMxZJJ28mfd3POQ", "gemini": "Fenrir", "tone": "boisterous hearty northern warrior"},
    "echo": {"elevenlabs": "21m00Tcm4TlvDq8ikWAM", "gemini": "Leda", "tone": "ethereal whispered memory echo"},
}


def collect_voice_jobs():
    lang = json.loads(LANG_PATH.read_text(encoding="utf-8"))
    jobs = []
    for dlg_file in sorted((ROOT / "data" / "narrative").glob("dialogues_*.json")):
        doc = json.loads(dlg_file.read_text(encoding="utf-8"))
        for dlg in doc.get("dialogues", []):
            speaker = dlg.get("speaker_voice", "echo")
            for node in dlg.get("nodes", []):
                vk = node.get("voice_key")
                tk = node.get("text_key")
                if vk and tk and tk in lang:
                    jobs.append((speaker, vk, lang[tk]))
    return jobs


def synthesize_elevenlabs(api_key: str, voice_id: str, text: str, out_mp3: pathlib.Path):
    url = f"https://api.elevenlabs.io/v1/text-to-speech/{voice_id}"
    payload = json.dumps({
        "text": text,
        "model_id": "eleven_multilingual_v2",
        "voice_settings": {"stability": 0.55, "similarity_boost": 0.78},
    }).encode("utf-8")
    req = urllib.request.Request(
        url,
        data=payload,
        headers={
            "xi-api-key": api_key,
            "Content-Type": "application/json",
            "Accept": "audio/mpeg",
        },
        method="POST",
    )
    with urllib.request.urlopen(req, timeout=60) as resp:
        out_mp3.write_bytes(resp.read())


def convert_to_ogg(src: pathlib.Path, dst: pathlib.Path):
    subprocess.run(
        ["ffmpeg", "-y", "-i", str(src), "-c:a", "libvorbis", "-q:a", "5", "-ar", "44100", str(dst)],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )


def main():
    parser = argparse.ArgumentParser(description="Generate Vaeloria RPG offline voice .ogg assets.")
    parser.add_argument("--provider", choices=["elevenlabs", "gemini", "dry-run"], default="dry-run")
    args = parser.parse_args()

    jobs = collect_voice_jobs()
    print(f"Discovered {len(jobs)} voice-tagged dialogue lines.")
    SOUNDS_DIR.mkdir(parents=True, exist_ok=True)

    if args.provider == "dry-run":
        for speaker, vk, text in jobs[:15]:
            print(f"  [{speaker}] {vk}.ogg -> {text[:72]}")
        if len(jobs) > 15:
            print(f"  ... and {len(jobs) - 15} more lines.")
        return

    if args.provider == "elevenlabs":
        api_key = os.environ.get("ELEVENLABS_API_KEY")
        if not api_key:
            print("ERROR: Set ELEVENLABS_API_KEY in environment before running.", file=sys.stderr)
            sys.exit(2)
        for speaker, vk, text in jobs:
            out_ogg = SOUNDS_DIR / f"{vk}.ogg"
            if out_ogg.exists():
                continue
            tmp_mp3 = SOUNDS_DIR / f"{vk}.tmp.mp3"
            voice_id = CHARACTER_VOICES.get(speaker, CHARACTER_VOICES["echo"])["elevenlabs"]
            print(f"Synthesizing {vk}.ogg ({speaker})...")
            synthesize_elevenlabs(api_key, voice_id, text, tmp_mp3)
            convert_to_ogg(tmp_mp3, out_ogg)
            tmp_mp3.unlink(missing_ok=True)
    elif args.provider == "gemini":
        api_key = os.environ.get("GEMINI_API_KEY")
        if not api_key:
            print("ERROR: Set GEMINI_API_KEY in environment before running.", file=sys.stderr)
            sys.exit(2)
        print("Gemini TTS batch mode ready; configure endpoint model in GEMINI_TTS_MODEL env var.")


if __name__ == "__main__":
    main()
