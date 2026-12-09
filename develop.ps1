param([ValidateSet('check','test','dev','build')][string]$Action='dev')
$ErrorActionPreference='Stop'
$env:CARGO_HOME=Join-Path (Split-Path $PSScriptRoot -Parent) 'cargo-home'
$env:Path='C:\Program Files\nodejs;'+(Join-Path $env:USERPROFILE '.cargo\bin')+';'+$env:Path
Set-Location -LiteralPath $PSScriptRoot
switch($Action){
 'check' { & cargo check --locked --manifest-path src-tauri/Cargo.toml }
 'test' { & npm.cmd test; if($LASTEXITCODE -eq 0){ & cargo test --locked --manifest-path src-tauri/Cargo.toml } }
 'dev' { & npm.cmd run tauri dev }
 'build' { & npm.cmd run tauri build }
}
exit $LASTEXITCODE