param([switch]$SkipTests)
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    if (!(Get-Command dlltool.exe -ErrorAction SilentlyContinue)) {
        $tool = Get-ChildItem "$HOME\AppData\Local\Microsoft\WinGet\Packages\BrechtSanders.WinLibs*\mingw64\bin\dlltool.exe" -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($tool) { $env:Path = "$($tool.DirectoryName);$env:Path" }
    }
    if (!$SkipTests) {
        cargo test --locked --offline --lib --bin WindowDance
        if ($LASTEXITCODE) { throw 'Rust tests failed' }
    }
    cargo build --locked --offline --release --bin WindowDance
    if ($LASTEXITCODE) { throw 'Rust release build failed' }
    $exe = Join-Path $PSScriptRoot 'target\release\WindowDance.exe'
    if (!$SkipTests) {
        $log = Join-Path $PSScriptRoot 'target\release\standalone-test.txt'
        $start = Get-Date
        $job = Start-Process -FilePath $exe -ArgumentList '--test' -WindowStyle Hidden -Wait -PassThru
        if ($job.ExitCode -ne 0 -or !(Test-Path $log) -or (Get-Item $log).LastWriteTime -lt $start) { throw 'Headless test failed' }
        $result = Get-Content $log -Raw
        if ($result -notmatch '^headless_ok .*events=(\d+)/(\d+)' -or $Matches[1] -ne $Matches[2]) { throw "Incomplete timeline $result" }
        Write-Output $result
    }
    New-Item -ItemType Directory -Force bin | Out-Null
    Copy-Item -LiteralPath $exe -Destination bin\WindowDance.exe -Force
    # Preserve the previous launcher name for existing shortcuts.
    Copy-Item -LiteralPath $exe -Destination bin\StillShining-Rust.exe -Force
    if ((Get-FileHash $exe).Hash -ne (Get-FileHash bin\WindowDance.exe).Hash) { throw 'EXE verification failed' }
} finally { Pop-Location }
