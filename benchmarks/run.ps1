$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
$Air = if ($env:AIR) { $env:AIR } else { Join-Path $Root "compiler\target\release\air.exe" }
$Work = Join-Path $env:TEMP ("airlang-bench-" + [guid]::NewGuid())
New-Item -ItemType Directory -Force -Path $Work | Out-Null
$Exe = Join-Path $Work "benchmark.exe"
try {
    Push-Location $Root
    $compile = [System.Diagnostics.Stopwatch]::StartNew()
    & $Air build benchmarks/benchmark.air -o $Exe
    $compile.Stop()
    if ($LASTEXITCODE -ne 0) { throw "La compilation du benchmark a échoué." }
    $run = [System.Diagnostics.Stopwatch]::StartNew()
    & $Exe
    $run.Stop()
    if ($LASTEXITCODE -ne 0) { throw "L'exécution du benchmark a échoué." }
    $size = (Get-Item $Exe).Length
    [PSCustomObject]@{
        Compilation_ms = [math]::Round($compile.Elapsed.TotalMilliseconds, 3)
        Execution_ms = [math]::Round($run.Elapsed.TotalMilliseconds, 3)
        Binary_bytes = $size
    } | Format-List
} finally {
    Pop-Location
    Remove-Item -Recurse -Force $Work -ErrorAction SilentlyContinue
}
