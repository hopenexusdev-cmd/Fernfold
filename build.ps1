param([switch]$Compatibility,[switch]$BrowserTests)
$ErrorActionPreference='Stop'
Set-Location -LiteralPath $PSScriptRoot
if(!$env:CARGO_TARGET_DIR){$env:CARGO_TARGET_DIR=Join-Path $PSScriptRoot 'target'}
$env:TEMP=Join-Path $PSScriptRoot '.temp'
$env:TMP=$env:TEMP
$studio=Join-Path $PSScriptRoot 'Studio-Test'
New-Item -Type Directory -Force -Path $env:TEMP,$studio | Out-Null
$build=@('--offline','--release','--locked','-j','6')
$binary='fernfold'
$destination=Join-Path $studio 'Fernfold-Native.exe'
$report=Join-Path $studio 'NativeWorkspace\native-report.json'
if($Compatibility){
    $binary='canvas'
    $build+=@('--features','web-compat')
    $destination=Join-Path $studio 'Fernfold-Compatibility.exe'
    $report=Join-Path $studio 'Workspace\smoke-report.json'
}
if(Get-Process -Name ([IO.Path]::GetFileNameWithoutExtension($destination)) -ErrorAction SilentlyContinue | Where-Object {$_.Path -eq $destination}){
    throw "This test build is currently open. No files were replaced."
}
cargo test @build --bin $binary
if($LASTEXITCODE){throw 'Rust tests failed'}
cargo build @build --bin $binary
if($LASTEXITCODE){throw 'Rust build failed'}
Copy-Item -LiteralPath (Join-Path $env:CARGO_TARGET_DIR "release\$binary.exe") -Destination $destination
$start=Get-Date
$test=Start-Process -WorkingDirectory $PSScriptRoot -FilePath $destination -WindowStyle Hidden -ArgumentList '--self-test' -PassThru
if(!$test.WaitForExit(30000)){throw 'Self-test timed out'}
if($test.ExitCode -ne 0){throw "Self-test failed with exit code $($test.ExitCode)"}
$result=Get-Content -LiteralPath $report -Raw | ConvertFrom-Json
if((Get-Item -LiteralPath $report).LastWriteTime -lt $start -or !$result.ok){throw 'Invalid or stale report'}
if(!$Compatibility -and !$result.window_messages){throw 'Window message checks did not complete'}
if($BrowserTests){
    if($Compatibility){
        node tools/test.cjs
        if($LASTEXITCODE){throw 'Browser screen tests failed'}
        node tools/editing.cjs
    }else{
        node tools/native-output.cjs
    }
    if($LASTEXITCODE){throw 'Browser verification failed'}
}
Write-Output "Verified $destination"
$result
