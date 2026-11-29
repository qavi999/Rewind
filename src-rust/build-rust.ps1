param(
    [string]$Release = "v0.3",
    [string]$Build = "rust"
)

$ErrorActionPreference = "Stop"

# Stop running Rewind instance if locking output exe
Get-Process -Name "Rewind" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 300

$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
$llvmBin = (Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\MartinStorsjo.LLVM-MinGW*" -Recurse -Filter "x86_64-w64-mingw32-dlltool.exe" -ErrorAction SilentlyContinue | Select-Object -First 1).DirectoryName
if ($llvmBin) {
    $env:Path = "$cargoBin;$llvmBin;$env:Path"
} else {
    $env:Path = "$cargoBin;$env:Path"
}

$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$rootDir = Split-Path -Parent $scriptDir
$outDir = Join-Path $rootDir "builds\$Release\$Build"
if (-not (Test-Path $outDir)) {
    New-Item -ItemType Directory -Path $outDir -Force | Out-Null
}
$outExe = Join-Path $outDir "Rewind.exe"

Write-Host "Kompilacja Rewind (Rust standalone x86_64 Windows EXE)..." -ForegroundColor Cyan
Push-Location $scriptDir
cargo test --release
if ($LASTEXITCODE -ne 0) {
    Pop-Location
    exit $LASTEXITCODE
}
cargo build --release
$buildExit = $LASTEXITCODE
Pop-Location
if ($buildExit -ne 0) {
    Write-Host "Błąd kompilacji Rust!" -ForegroundColor Red
    exit $buildExit
}

$builtExe = Join-Path $scriptDir "target\release\rewind.exe"
Copy-Item -Path $builtExe -Destination $outExe -Force
$sizeMb = [math]::Round((Get-Item $outExe).Length / 1MB, 2)
Write-Host "Sukces! Samodzielny Rust EXE gotowy: $outExe ($sizeMb MB)" -ForegroundColor Green
