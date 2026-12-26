$ErrorActionPreference='Stop'
Set-Location -LiteralPath $PSScriptRoot
$env:CARGO_TARGET_DIR=Join-Path $PSScriptRoot 'target'
$env:TEMP=Join-Path $PSScriptRoot '.temp'
$env:TMP=$env:TEMP
New-Item -Type Directory -Force -Path $env:TEMP,'Studio'|Out-Null
cargo test --offline --release --locked
if($LASTEXITCODE){throw 'Tests failed'}
cargo build --offline --release --locked -j 6
if($LASTEXITCODE){throw 'Build failed'}
Copy-Item -LiteralPath target/release/canvas.exe -Destination Studio/Canvas.exe
$start=Get-Date
$p=Start-Process -FilePath "$PSScriptRoot/Studio/Canvas.exe" -WindowStyle Hidden -ArgumentList '--self-test' -PassThru
if(!$p.WaitForExit(20000)){throw 'Self-test timeout'}
$r=Get-Item 'Studio/Workspace/smoke-report.json'
if($r.LastWriteTime -lt $start -or !(Get-Content $r.FullName -Raw|ConvertFrom-Json).ok){throw 'Native smoke test failed'}
Write-Output 'Canvas verified'
