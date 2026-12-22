param([switch]$SkipTests)
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    # Restore the bundled Solace frames without overwriting a Studio export.
    $track = Join-Path $PSScriptRoot 'maps\solace\chart.wdj'
    $chart = Join-Path $PSScriptRoot 'maps\solace\chart.json'
    if (!(Test-Path -LiteralPath $track) -and (Test-Path -LiteralPath "$track.part00") -and
        (Test-Path -LiteralPath $chart) -and
        (Get-Content -LiteralPath $chart -Raw -Encoding UTF8 | ConvertFrom-Json).techniques.Count -gt 0) {
        $tmp = "$track.$([guid]::NewGuid()).tmp"
        try {
            $outFile = [IO.File]::Create($tmp)
            try {
                foreach ($suffix in '00','01','02') {
                    $part = [IO.File]::OpenRead("$track.part$suffix")
                    try { $part.CopyTo($outFile) } finally { $part.Dispose() }
                }
            } finally { $outFile.Dispose() }
            if ((Get-FileHash -LiteralPath $tmp -Algorithm SHA256).Hash -ne 'd6e5d88a2f91526bad10c37ca21a1f7d324fc7aad7180d63bb69f0ab754677c8') {
                throw 'Solace frame data failed SHA-256 verification'
            }
            [IO.File]::Move($tmp, $track)
        } finally {
            if (Test-Path -LiteralPath $tmp) { Remove-Item -LiteralPath $tmp }
        }
    }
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
