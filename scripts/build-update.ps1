param(
    [string]$KeyPath = (Join-Path $HOME '.tauri\RuriMediaViewr\updater.key')
)

$ErrorActionPreference = 'Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    $config = Get-Content -Raw src-tauri/tauri.conf.json | ConvertFrom-Json
    $version = $config.version
    $package = Get-Content -Raw package.json | ConvertFrom-Json
    if ($version -notmatch '^\d+\.\d+\.\d+$' -or $package.version -ne $version) {
        throw 'Set matching stable versions in package.json and tauri.conf.json.'
    }
    if (-not (Test-Path -LiteralPath $KeyPath -PathType Leaf) -or
        (Get-Content -Raw -LiteralPath "$KeyPath.pub").Trim() -cne $config.plugins.updater.pubkey) {
        throw 'The updater signing key is missing or does not match tauri.conf.json.'
    }

    $target = 'x86_64-pc-windows-msvc'
    $release = "src-tauri/target/$target/release"
    $out = New-Item -ItemType Directory -Force -Path "src-tauri/target/update/v$version"
    $tauri = Join-Path $PWD 'node_modules/.bin/tauri.cmd'
    & $tauri build --target $target --bundles nsis
    if ($LASTEXITCODE) { throw 'Tauri build failed.' }

    $assets = [ordered]@{
        'windows-x86_64-portable' = "$release/RuriMediaViewr.exe"
        'windows-x86_64-nsis' = "$release/bundle/nsis/RuriMediaViewr_$($version)_x64-setup.exe"
    }
    $platforms = [ordered]@{}
    foreach ($asset in $assets.GetEnumerator()) {
        $path = $asset.Value
        $name = Split-Path -Leaf $path
        $options = @()
        if (-not $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD) { $options += '--password=' }
        & $tauri signer sign -f $KeyPath --app-version $version @options $path | Out-Null
        if ($LASTEXITCODE) { throw "Could not sign $name." }
        Copy-Item -LiteralPath $path -Destination $out.FullName -Force
        $platforms[$asset.Key] = [ordered]@{
            url = "https://github.com/flandre520/RuriMediaViewr/releases/download/v$version/$name"
            signature = (Get-Content -Raw -LiteralPath "$path.sig").Trim()
        }
    }
    $manifest = [ordered]@{version = $version; platforms = $platforms} | ConvertTo-Json -Depth 5
    [IO.File]::WriteAllText((Join-Path $out.FullName 'latest.json'), $manifest, [Text.UTF8Encoding]::new($false))
    cargo test --manifest-path src-tauri/Cargo.toml --target $target --release --features tauri/custom-protocol --locked --lib verify_release_assets -- --ignored
    if ($LASTEXITCODE) { throw 'Release verification failed. Do not publish these files.' }
    Write-Output "Verified release v$version in $($out.FullName)"
} finally {
    Pop-Location
}
