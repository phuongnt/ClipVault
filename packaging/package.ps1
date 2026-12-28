#requires -Version 7
param([string]$Exe = 'target/release/clipvault.exe', [switch]$Store)
$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot/.."
$version = (Get-Content Cargo.toml | Select-String '^version = "([0-9.]+)"').Matches[0].Groups[1].Value
$info = (Get-Item $Exe).VersionInfo
if ($info.ProductName -cne 'ClipVault' -or $info.ProductVersion -cne $version -or $info.FileVersion -cne $version) {
    throw 'Wrong product or version. Run cargo build --release --locked without preview.'
}
if ($env:GITHUB_REF_TYPE -eq 'tag' -and $env:GITHUB_REF_NAME -cne "v$version") { throw 'Tag/version mismatch' }
[xml]$manifest = Get-Content "$PSScriptRoot/AppxManifest.xml" -Raw
$id = $manifest.Package.Identity
$id.Version = "$version.0"
if ($Store) {
    if (!$env:STORE_NAME -or !$env:STORE_PUBLISHER -or !$env:STORE_DISPLAY) { throw 'Missing Partner Center identity' }
    $id.Name = $env:STORE_NAME
    $id.Publisher = $env:STORE_PUBLISHER
    $manifest.Package.Properties.PublisherDisplayName = $env:STORE_DISPLAY
}
$tool = (Get-ChildItem "${env:ProgramFiles(x86)}/Windows Kits/10/bin/*/x64/makeappx.exe" |
    Sort-Object { [version]$_.Directory.Parent.Name } -Descending | Select-Object -First 1).FullName
$stage = "$pwd/target/msix-$([guid]::NewGuid())"
$out = "$pwd/dist/$version"
New-Item -ItemType Directory -Force "$stage/Assets",$out | Out-Null
Copy-Item $Exe "$stage/ClipVault.exe"
Copy-Item $Exe "$out/ClipVault.exe"
Copy-Item LICENSE $stage
$manifest.Save("$stage/AppxManifest.xml")
Add-Type -AssemblyName System.Drawing
$ico = [Drawing.Icon]::ExtractAssociatedIcon("$stage/ClipVault.exe")
$bitmap = $ico.ToBitmap()
foreach ($pair in @{Store=50; Medium=150; Small=44}.GetEnumerator()) {
    $img = [Drawing.Bitmap]::new($bitmap,[int]$pair.Value,[int]$pair.Value)
    $img.Save("$stage/Assets/$($pair.Key).png",[Drawing.Imaging.ImageFormat]::Png)
    $img.Dispose()
}
$bitmap.Dispose()
$ico.Dispose()
$package = "$out/ClipVault-$version-x64.msix"
& $tool pack /o /d $stage /p $package
if ($LASTEXITCODE) { throw 'MakeAppx pack failed' }
& $tool unpack /p $package /d "$stage-unpacked"
if ($LASTEXITCODE -or (Get-FileHash "$stage-unpacked/ClipVault.exe").Hash -ne (Get-FileHash $Exe).Hash) { throw 'Package verification failed' }
$hashes = foreach ($path in "$out/ClipVault.exe",$package) {
    "{0}  {1}" -f (Get-FileHash $path).Hash.ToLowerInvariant(),(Split-Path $path -Leaf)
}
$hashes | Set-Content "$out/SHA256SUMS" -Encoding ascii
Write-Host "Verified $stage-unpacked"
