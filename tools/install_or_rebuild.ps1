$ErrorActionPreference = "Stop"
$hl = Join-Path $env:LOCALAPPDATA "Programs\Horizon Launcher\horizon-launcher.exe"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$inst = Join-Path $env:APPDATA "horizon\instances\vaeloriarpg"

Write-Host "1. Validating balance & narrative data..."
python "$root\tools\balance_sim.py"
python "$root\tools\validate_all_data.py"

Write-Host "2. Running Rust unit tests..."
$rustDirs = Get-ChildItem (Join-Path $env:APPDATA "horizon-launcher\rust") -Directory -ErrorAction SilentlyContinue | Sort-Object Name -Descending
if ($rustDirs) {
    $env:PATH = (Join-Path $rustDirs[0].FullName "bin") + ";" + $env:PATH
}
Push-Location $root
cargo test
Pop-Location

Write-Host "3. Packing POSIX-safe resourcepack, vaeloria.hmod & rust_steve_model.hmod..."
python -c @"
import os, zipfile, shutil

def pack_posix(src_dir, out_zip, skip=()):
    with zipfile.ZipFile(out_zip, 'w', zipfile.ZIP_DEFLATED) as zf:
        for r, ds, fs in os.walk(src_dir):
            ds[:] = [d for d in ds if d not in skip]
            for f in fs:
                full = os.path.join(r, f)
                rel = os.path.relpath(full, src_dir).replace(os.sep, '/')
                zf.write(full, rel)

rsm_tex_src = r'$root\mods\rust_steve_model\assets\rust_steve_model\textures\entity'
rsm_tex_rp = r'$root\modpack\resourcepacks\vaeloria_assets\assets\rust_steve_model\textures\entity'
os.makedirs(rsm_tex_rp, exist_ok=True)
for f in os.listdir(rsm_tex_src):
    if f.endswith('.png'):
        shutil.copy2(os.path.join(rsm_tex_src, f), os.path.join(rsm_tex_rp, f))

rp_out = r'$root\modpack\vaeloria_assets.zip'
pack_posix(r'$root\modpack\resourcepacks\vaeloria_assets', rp_out)
shutil.copy2(rp_out, r'$inst\resourcepacks\vaeloria_assets.zip')

pack_posix(r'$root\mods\vaeloria', r'$inst\horizon-native-mods\vaeloria.hmod', skip=('target', '.horizon'))
pack_posix(r'$root\mods\rust_steve_model', r'$inst\horizon-native-mods\rust_steve_model.hmod', skip=('target', '.horizon'))
print('Packed vaeloria_assets.zip + vaeloria.hmod + rust_steve_model.hmod cleanly!')
"@

Write-Host "4. Building all native mods into VaeloriaRPG instance..."
$p = Start-Process -FilePath $hl -ArgumentList @('native-build', '--instance', 'VaeloriaRPG', '--trust-native-code', '-v') -NoNewWindow -Wait -PassThru
if ($p.ExitCode -ne 0) { throw "native-build exited with code $($p.ExitCode)" }
Write-Host "Done! Open Horizon Launcher and launch VaeloriaRPG."
