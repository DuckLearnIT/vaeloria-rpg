"""Helper script to import any open-source Blockbench Bedrock (.geo.json + .animation.json + .png)
model pack into Horizon's `VaeloriaRPG/custom_models/` directory for Rust Steve Model (RSM).
"""
import argparse
import os
import shutil

DEFAULT_DEST = os.path.join(
    os.environ.get("APPDATA", os.path.expanduser("~")),
    "horizon",
    "instances",
    "vaeloriarpg",
    "custom_models",
)


def main():
    ap = argparse.ArgumentParser(description="Import a Bedrock .geo.json model folder into Rust Steve Model")
    ap.add_argument("source_dir", help="Folder containing *.geo.json (and optional *.animation.json / *.png)")
    ap.add_argument("--name", help="Custom model folder name (defaults to basename of source_dir)")
    ap.add_argument("--dest", default=DEFAULT_DEST)
    args = ap.parse_args()

    name = args.name or os.path.basename(os.path.normpath(args.source_dir))
    target = os.path.join(args.dest, name)
    os.makedirs(target, exist_ok=True)
    copied = []
    for root, _, files in os.walk(args.source_dir):
        for f in files:
            if f.endswith((".geo.json", ".animation.json", ".png")):
                shutil.copy2(os.path.join(root, f), os.path.join(target, f))
                copied.append(f)
    print(f"Imported '{name}' -> {target} ({len(copied)} files: {', '.join(copied)})")
    print("In-game: press [Y] -> click 'Nạp Lại Folder' or run `/rsm reload`!")


if __name__ == "__main__":
    main()
